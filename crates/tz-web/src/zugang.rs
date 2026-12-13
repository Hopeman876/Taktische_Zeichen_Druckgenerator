//! Zugang ohne Benutzerkonten: ein gemeinsamer Zugangscode, danach eine serverseitige Sitzung.
//!
//! - Das Sitzungs-Token (32 Zufallsbytes) steht nur im Cookie (`HttpOnly`, `SameSite=Lax`,
//!   `Secure`); die Datenbank kennt nur seinen SHA-256-Hash. Abmelden wirkt sofort.
//! - Der Code wird ueber seinen Hash in konstanter Zeit verglichen.
//! - Fehlversuche sind je Client-Adresse begrenzt (hinter dem Reverse-Proxy mit
//!   `PROXY_VERTRAUEN=true` die Adresse aus `X-Forwarded-For`).

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::zustand::Geteilt;

pub const COOKIE_NAME: &str = "tzdg_sitzung";
const TOKEN_BYTES: usize = 32;
/// Hoechstens so viele Fehlversuche je Adresse im Zeitfenster.
const MAX_FEHLVERSUCHE: u32 = 10;
const FEHLVERSUCH_FENSTER: Duration = Duration::from_secs(15 * 60);
/// Verzoegerung jeder falschen Eingabe (bremst Durchprobieren zusaetzlich).
const FEHLVERSUCH_PAUSE: Duration = Duration::from_millis(500);
const SEKUNDEN_JE_STUNDE: i64 = 3600;

/// Fehlversuche je Client-Adresse: Anzahl und Beginn des Zeitfensters.
#[derive(Default)]
pub struct Fehlversuche(Mutex<HashMap<String, (u32, Instant)>>);

impl Fehlversuche {
    pub(crate) fn gesperrt(&self, adresse: &str) -> bool {
        let Ok(mut map) = self.0.lock() else { return true };
        map.retain(|_, (_, seit)| seit.elapsed() < FEHLVERSUCH_FENSTER);
        map.get(adresse).is_some_and(|(n, _)| *n >= MAX_FEHLVERSUCHE)
    }

    pub(crate) fn merken(&self, adresse: &str) {
        if let Ok(mut map) = self.0.lock() {
            map.entry(adresse.to_string()).or_insert((0, Instant::now())).0 += 1;
        }
    }

    fn vergessen(&self, adresse: &str) {
        if let Ok(mut map) = self.0.lock() {
            map.remove(adresse);
        }
    }
}

pub fn hash_hex(daten: &[u8]) -> String {
    Sha256::digest(daten).iter().map(|b| format!("{b:02x}")).collect()
}

/// Vergleich in konstanter Zeit (ueber die Hashes, damit auch die Laenge nichts verraet).
fn gleich(a: &str, b: &str) -> bool {
    let (ha, hb) = (Sha256::digest(a.as_bytes()), Sha256::digest(b.as_bytes()));
    ha.iter().zip(hb.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Neues zufaelliges Token als Hex-Text.
pub fn neues_token() -> Result<String, String> {
    let mut bytes = [0u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(|e| format!("Zufallsquelle: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn jetzt() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Wert eines Cookies aus der Anfrage (leere Werte zaehlen nicht).
pub fn cookie_wert(headers: &HeaderMap, gesucht: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|teil| teil.trim().split_once('='))
        .find(|(name, wert)| *name == gesucht && !wert.is_empty())
        .map(|(_, wert)| wert.to_string())
}

/// Wert des Sitzungs-Cookies aus der Anfrage.
fn cookie(headers: &HeaderMap) -> Option<String> {
    cookie_wert(headers, COOKIE_NAME)
}

/// Client-Adresse fuer die Begrenzung der Fehlversuche.
pub(crate) fn adresse(z: &Geteilt, headers: &HeaderMap, peer: Option<SocketAddr>) -> String {
    let weitergeleitet = z
        .konfig
        .proxy_vertrauen
        .then(|| {
            headers.get("x-forwarded-for")?.to_str().ok()?.split(',').next().map(|s| s.trim().to_string())
        })
        .flatten();
    weitergeleitet.or_else(|| peer.map(|p| p.ip().to_string())).unwrap_or_else(|| "unbekannt".into())
}

/// Ist die Anfrage angemeldet?
pub fn angemeldet(z: &Geteilt, headers: &HeaderMap) -> bool {
    cookie(headers).is_some_and(|t| z.db.sitzung_gueltig(&hash_hex(t.as_bytes()), jetzt()).unwrap_or(false))
}

fn set_cookie(z: &Geteilt, wert: &str, max_age: i64) -> HeaderValue {
    let secure = if z.konfig.cookie_secure { "; Secure" } else { "" };
    let text = format!("{COOKIE_NAME}={wert}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}");
    HeaderValue::from_str(&text).unwrap_or_else(|_| HeaderValue::from_static(""))
}

#[derive(Deserialize)]
pub struct Anmeldung {
    code: String,
}

#[derive(Serialize)]
pub struct SitzungStatus {
    angemeldet: bool,
    app_name: String,
}

fn meldung(status: StatusCode, text: &str) -> Response {
    (status, Json(serde_json::json!({ "fehler": text }))).into_response()
}

pub async fn sitzung(State(z): State<Geteilt>, headers: HeaderMap) -> Json<SitzungStatus> {
    Json(SitzungStatus { angemeldet: angemeldet(&z, &headers), app_name: z.konfig.app_name.clone() })
}

pub async fn anmelden(
    State(z): State<Geteilt>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(a): Json<Anmeldung>,
) -> Response {
    let adresse = adresse(&z, &headers, Some(peer));
    if z.fehlversuche.gesperrt(&adresse) {
        log::warn!("Anmeldung gesperrt (zu viele Fehlversuche) fuer {adresse}");
        return meldung(
            StatusCode::TOO_MANY_REQUESTS,
            "Zu viele Fehlversuche. Bitte später erneut versuchen.",
        );
    }
    if !gleich(a.code.trim(), &z.konfig.zugang_code) {
        z.fehlversuche.merken(&adresse);
        tokio::time::sleep(FEHLVERSUCH_PAUSE).await;
        log::warn!("Falscher Zugangscode von {adresse}");
        return meldung(StatusCode::UNAUTHORIZED, "Der Zugangscode ist falsch.");
    }
    z.fehlversuche.vergessen(&adresse);
    let token = match neues_token() {
        Ok(t) => t,
        Err(e) => return meldung(StatusCode::INTERNAL_SERVER_ERROR, &e),
    };
    let dauer = z.konfig.sitzung_stunden as i64 * SEKUNDEN_JE_STUNDE;
    let jetzt = jetzt();
    if let Err(e) = z.db.sitzung_anlegen(&hash_hex(token.as_bytes()), jetzt, jetzt + dauer) {
        log::error!("{e}");
        return meldung(StatusCode::INTERNAL_SERVER_ERROR, "Anmeldung derzeit nicht möglich.");
    }
    log::info!("Anmeldung von {adresse}");
    let mut antwort = Json(serde_json::json!({ "angemeldet": true })).into_response();
    antwort.headers_mut().insert(header::SET_COOKIE, set_cookie(&z, &token, dauer));
    antwort
}

pub async fn abmelden(State(z): State<Geteilt>, headers: HeaderMap) -> Response {
    if let Some(t) = cookie(&headers) {
        if let Err(e) = z.db.sitzung_loeschen(&hash_hex(t.as_bytes())) {
            log::error!("{e}");
        }
    }
    let mut antwort = Json(serde_json::json!({ "angemeldet": false })).into_response();
    antwort.headers_mut().insert(header::SET_COOKIE, set_cookie(&z, "", 0));
    antwort
}

/// Middleware: nur angemeldete Anfragen durchlassen.
pub async fn pflicht(State(z): State<Geteilt>, request: Request, next: Next) -> Response {
    if angemeldet(&z, request.headers()) {
        next.run(request).await
    } else {
        meldung(StatusCode::UNAUTHORIZED, "Nicht angemeldet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_ist_zufaellig_und_hex() {
        let (a, b) = (neues_token().unwrap(), neues_token().unwrap());
        assert_eq!(a.len(), TOKEN_BYTES * 2);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn vergleich_und_cookie() {
        assert!(gleich("geheim123", "geheim123"));
        assert!(!gleich("geheim123", "geheim12"));
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("a=1; tzdg_sitzung=abc; b=2"));
        assert_eq!(cookie(&h).as_deref(), Some("abc"));
    }

    #[test]
    fn fehlversuche_sperren_nach_grenze() {
        let f = Fehlversuche::default();
        for _ in 0..MAX_FEHLVERSUCHE {
            assert!(!f.gesperrt("1.2.3.4"));
            f.merken("1.2.3.4");
        }
        assert!(f.gesperrt("1.2.3.4"));
        assert!(!f.gesperrt("5.6.7.8"), "andere Adresse nicht betroffen");
        f.vergessen("1.2.3.4");
        assert!(!f.gesperrt("1.2.3.4"));
    }
}
