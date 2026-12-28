//! Online-Bingo: eine Spielsitzung mit einem gemeinsamen Teilnahme-Link und mehreren Runden.
//!
//! - **Anlegen** nur mit Zugangscode (`POST /api/bingo/sitzung`). Die Zeichen werden dabei
//!   einmal als Bild gerendert; Teilnehmer sehen nie den Vorlagenkatalog.
//! - **Leitung**: Token im Header `x-bingo-leitung` (im Browser nur im URL-Fragment, also nie
//!   in Server-Logs oder Referrern). Sie bestaetigt die Teilnehmer, startet Runden, zieht.
//! - **Teilnehmer**: Teilnahme-Token im Header `x-bingo-teilnahme` (aus dem gemeinsamen Link),
//!   danach ein Geraete-Cookie. Ein zweites Geraet mit demselben Namen braucht die Zustimmung
//!   der Leitung. Wer waehrend einer Runde beitritt, spielt ab der naechsten mit.
//! - **Live**: `GET` mit `?stand=n` wartet bis zu [`WARTEN`] auf eine Aenderung (Long-Polling).
//! - Markieren: nie mehr Felder als Ziehungen. Ein Bingo ist gueltig, wenn eine Reihe
//!   vollstaendig markiert ist und alle markierten Zeichen dieser Reihe gezogen sind.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::time::Duration;

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tz_core::bingo::{lose_karten, BingoFeld, BingoKarte, Zufall};
use tz_core::config::grenzen;
use tz_core::katalog::VorlageRef;
use tz_core::spiel::SpielZeichen;

use crate::basis::{Basis, Geteilt};
use crate::befehle::im_ordner;
use crate::db_bingo::{BingoDb, Geraet, Karte, Runde, Sitzung, SitzungInfo, Teilnehmer};
use crate::zugang::{self, hash_hex, jetzt, neues_token};

pub(crate) const LEITUNG_HEADER: &str = "x-bingo-leitung";
pub(crate) const TEILNAHME_HEADER: &str = "x-bingo-teilnahme";
const GERAET_COOKIE: &str = "tzdg_bingo";
/// Laenge der Sitzungs-Kennung (Hex-Zeichen); nur intern, nie Teil eines Links.
pub(crate) const ID_LAENGE: usize = 16;
pub const MAX_TEILNEHMER: usize = 100;
const MAX_NAME: usize = 30;
/// Laengste Bezeichnung einer Spielsitzung (Zeichen).
const MAX_BEZEICHNUNG: usize = 60;
pub(crate) const MAX_ZEICHEN: usize = 500;
/// Kantenlaenge der Zeichen-Bilder auf den Karten (Pixel).
const BILD_PX: u32 = 256;
/// Laengste Wartezeit einer Live-Abfrage; danach fragt der Browser erneut.
const WARTEN: Duration = Duration::from_secs(25);
/// Spielsitzungen ohne Aktivitaet werden nach so vielen Tagen geloescht.
pub const INAKTIV_TAGE: i64 = 7;
pub(crate) const SEKUNDEN_JE_TAG: i64 = 24 * 3600;
const MAX_QR_TEXT: usize = 512;
const QR_PX: u32 = 320;
const MODI: [&str; 2] = ["vor_ort", "verteilt"];
const MODUS_VERTEILT: &str = "verteilt";
/// Spielart dieser Sitzungen in der gemeinsamen Sitzungstabelle.
pub const SPIELART: &str = "bingo";

/// Aenderungszaehler je Spielsitzung fuer die Live-Abfragen.
#[derive(Default)]
pub struct Staende(std::sync::Mutex<HashMap<String, watch::Sender<u64>>>);

impl Staende {
    fn empfaenger(&self, id: &str) -> Option<watch::Receiver<u64>> {
        let mut map = self.0.lock().ok()?;
        // Startwert aus der Uhr: ein Stand aus einem frueheren Serverlauf passt nicht zufaellig
        let start = u64::try_from(chrono::Utc::now().timestamp_millis()).unwrap_or(1);
        Some(map.entry(id.to_string()).or_insert_with(|| watch::channel(start).0).subscribe())
    }

    pub(crate) fn melden(&self, id: &str) {
        if let Ok(map) = self.0.lock() {
            if let Some(s) = map.get(id) {
                s.send_modify(|n| *n += 1);
            }
        }
    }

    /// Wartende Live-Abfragen wecken (sie bekommen danach 404) und den Zaehler entfernen.
    fn entfernen(&self, id: &str) {
        self.melden(id);
        if let Ok(mut map) = self.0.lock() {
            map.remove(id);
        }
    }

    /// Wartet, bis sich der Stand gegenueber `bekannt` aendert (hoechstens [`WARTEN`]).
    pub(crate) async fn abwarten(&self, id: &str, bekannt: Option<u64>) -> u64 {
        let Some(mut rx) = self.empfaenger(id) else { return 0 };
        let aktuell = *rx.borrow_and_update();
        if bekannt == Some(aktuell) {
            let _ = tokio::time::timeout(WARTEN, rx.changed()).await;
        }
        let neu = *rx.borrow();
        neu
    }
}

// --- Hilfen ---------------------------------------------------------------------------------

/// Fehlerantwort: Status und Text fuer die Oberflaeche.
#[derive(Debug)]
pub struct Fehler(pub(crate) StatusCode, pub(crate) String);

impl IntoResponse for Fehler {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "fehler": self.1 }))).into_response()
    }
}

pub(crate) fn fehler(status: StatusCode, text: impl Into<String>) -> Fehler {
    Fehler(status, text.into())
}

pub(crate) fn intern(e: String) -> Fehler {
    log::error!("{e}");
    fehler(StatusCode::INTERNAL_SERVER_ERROR, "Interner Fehler, bitte erneut versuchen.")
}

pub(crate) fn ok() -> Response {
    Json(serde_json::json!({ "ok": true })).into_response()
}

pub(crate) type Ergebnis<T> = Result<T, Fehler>;

pub(crate) fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok().map(str::trim).filter(|t| !t.is_empty())
}

/// Das Teilnahme-Token haengt am Leitungs-Token: So kann die Leitung den Link jederzeit wieder
/// anzeigen, ohne dass er im Klartext gespeichert wird.
pub(crate) fn teilnahme_token(leitung: &str) -> String {
    hash_hex(format!("teilnahme:{leitung}").as_bytes())
}

pub(crate) fn nicht_gefunden() -> Fehler {
    fehler(StatusCode::NOT_FOUND, "Diese Spielsitzung gibt es nicht (mehr).")
}

/// Spielsitzung einer Spielart und Leitungs-Token aus dem Header. Eine Sitzung einer anderen
/// Spielart gilt als nicht gefunden (jedes Spiel hat seine eigenen Routen).
pub(crate) fn leitung_fuer(z: &Geteilt, headers: &HeaderMap, spielart: &str) -> Ergebnis<(Sitzung, String)> {
    let token = header_text(headers, LEITUNG_HEADER).ok_or_else(nicht_gefunden)?;
    match z.db.bingo_per_leitung(&hash_hex(token.as_bytes())).map_err(intern)? {
        Some(s) if s.spielart == spielart => Ok((s, token.to_string())),
        _ => Err(nicht_gefunden()),
    }
}

/// Spielsitzung einer Spielart zum Teilnahme-Token aus dem Header.
pub(crate) fn teilnahme_fuer(z: &Geteilt, headers: &HeaderMap, spielart: &str) -> Ergebnis<Sitzung> {
    let token = header_text(headers, TEILNAHME_HEADER).ok_or_else(nicht_gefunden)?;
    match z.db.bingo_per_teilnahme(&hash_hex(token.as_bytes())).map_err(intern)? {
        Some(s) if s.spielart == spielart => Ok(s),
        _ => Err(nicht_gefunden()),
    }
}

fn leitung(z: &Geteilt, headers: &HeaderMap) -> Ergebnis<(Sitzung, String)> {
    leitung_fuer(z, headers, SPIELART)
}

fn teilnahme(z: &Geteilt, headers: &HeaderMap) -> Ergebnis<Sitzung> {
    teilnahme_fuer(z, headers, SPIELART)
}

/// Geraet zum Cookie `cookie` (jedes Spiel hat ein eigenes Geraete-Cookie).
pub(crate) fn geraet_mit(
    z: &Geteilt,
    headers: &HeaderMap,
    sitzung: &Sitzung,
    cookie: &str,
) -> Ergebnis<Option<Geraet>> {
    match zugang::cookie_wert(headers, cookie) {
        Some(t) => z.db.geraet(&sitzung.id, &hash_hex(t.as_bytes())).map_err(intern),
        None => Ok(None),
    }
}

fn geraet(z: &Geteilt, headers: &HeaderMap, sitzung: &Sitzung) -> Ergebnis<Option<Geraet>> {
    geraet_mit(z, headers, sitzung, GERAET_COOKIE)
}

/// Teilnehmer, der mitspielt (kein wartendes Uebernahme-Geraet).
fn spieler(z: &Geteilt, headers: &HeaderMap, sitzung: &Sitzung) -> Ergebnis<Teilnehmer> {
    match geraet(z, headers, sitzung)? {
        Some(Geraet::Teilnehmer(t)) => Ok(t),
        _ => Err(nicht_beigetreten()),
    }
}

pub(crate) fn nicht_beigetreten() -> Fehler {
    fehler(StatusCode::FORBIDDEN, "Du bist dieser Spielsitzung (noch) nicht beigetreten.")
}

/// Geraete-Cookie `name`, gueltig nur fuer die API-Pfade unter `pfad`.
pub(crate) fn geraet_cookie_mit(z: &Geteilt, name: &str, pfad: &str, wert: &str) -> HeaderValue {
    let secure = if z.konfig.cookie_secure { "; Secure" } else { "" };
    let alter = INAKTIV_TAGE * SEKUNDEN_JE_TAG;
    let text = format!("{name}={wert}; Path={pfad}; HttpOnly; SameSite=Lax; Max-Age={alter}{secure}");
    HeaderValue::from_str(&text).unwrap_or_else(|_| HeaderValue::from_static(""))
}

fn geraet_cookie(z: &Geteilt, wert: &str) -> HeaderValue {
    geraet_cookie_mit(z, GERAET_COOKIE, "/api/bingo", wert)
}

/// Aenderung festhalten: Aktivitaet merken und alle Live-Abfragen wecken.
pub(crate) fn geaendert(z: &Geteilt, sitzung: &str) {
    if let Err(e) = z.db.bingo_aktiv(sitzung, jetzt()) {
        log::error!("{e}");
    }
    z.bingo.melden(sitzung);
}

/// Spielsitzung mit allem Zubehoer loeschen und offene Live-Abfragen beenden.
/// Einziger Weg zum Loeschen (Leitung, Uebersicht, Aufraeumen); `false` = gab es nicht (mehr).
pub(crate) fn sitzung_loeschen(z: &Basis, id: &str) -> Result<bool, String> {
    let geloescht = z.db.bingo_loeschen(id)?;
    z.bingo.entfernen(id);
    Ok(geloescht)
}

/// Koennte die Karte gewinnen (volle Reihe aus gezogenen Zeichen, Markierungen egal)?
fn gewonnen(karte: &Karte, groesse: usize, gezogen: &HashSet<usize>) -> bool {
    BingoKarte { felder: karte.felder.clone() }.gewonnen(groesse, |i| gezogen.contains(&i))
}

/// Gueltiges Bingo: eine Reihe, Spalte oder Diagonale ist vollstaendig markiert, und alle
/// markierten Zeichen dieser Reihe sind gezogen (der Joker zaehlt immer).
fn gueltiges_bingo(karte: &Karte, groesse: usize, gezogen: &HashSet<usize>) -> bool {
    // Felder durchnummerieren: geprueft wird je Feld, nicht je Zeichen
    let felder = karte.felder.iter().enumerate().map(|(i, f)| f.map(|_| i)).collect();
    BingoKarte { felder }.gewonnen(groesse, |feld| {
        karte.markiert.contains(&feld)
            && karte.felder.get(feld).copied().flatten().is_some_and(|z| gezogen.contains(&z))
    })
}

/// Felder mit einem bereits gezogenen Zeichen (ohne Joker).
fn treffer(karte: &Karte, gezogen: &HashSet<usize>) -> usize {
    karte.felder.iter().flatten().filter(|z| gezogen.contains(z)).count()
}

/// Markierte Felder, deren Zeichen (noch) nicht gezogen ist.
fn falsch_markiert(karte: &Karte, gezogen: &HashSet<usize>) -> usize {
    karte
        .markiert
        .iter()
        .filter(|&&f| karte.felder.get(f).copied().flatten().is_none_or(|z| !gezogen.contains(&z)))
        .count()
}

/// Gleiche Namen unterscheiden: zuerst mit dem Ordnernamen, notfalls mit einer Nummer.
/// Sonst wuesste beim Ziehen niemand, welches Zeichen gemeint ist.
pub(crate) fn eindeutige_namen(zeichen: &mut [(String, String, String)]) {
    let schluessel = |n: &str| n.to_lowercase();
    let mut anzahl: HashMap<String, usize> = HashMap::new();
    for (name, _, _) in zeichen.iter() {
        *anzahl.entry(schluessel(name)).or_default() += 1;
    }
    for (name, ordner, _) in zeichen.iter_mut() {
        if anzahl[&schluessel(name)] > 1 && !ordner.is_empty() {
            *name = format!("{name} ({ordner})");
        }
    }
    let mut vergeben: HashMap<String, usize> = HashMap::new();
    for (name, _, _) in zeichen.iter_mut() {
        let n = vergeben.entry(schluessel(name)).or_default();
        *n += 1;
        if *n > 1 {
            *name = format!("{name} ({n})");
        }
    }
}

pub(crate) fn zufallszahl() -> Ergebnis<u32> {
    let mut b = [0u8; 4];
    getrandom::fill(&mut b).map_err(|e| intern(format!("Zufallsquelle: {e}")))?;
    Ok(u32::from_le_bytes(b))
}

/// Name pruefen: getrimmt, 1 bis [`MAX_NAME`] Zeichen, keine Steuerzeichen.
pub(crate) fn name_pruefen(name: &str) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let laenge = name.chars().count();
    if laenge == 0 {
        Err("Bitte einen Namen eingeben.".into())
    } else if laenge > MAX_NAME {
        Err(format!("Der Name darf höchstens {MAX_NAME} Zeichen lang sein."))
    } else if name.chars().any(char::is_control) {
        Err("Der Name enthält unzulässige Zeichen.".into())
    } else {
        Ok(name)
    }
}

/// Bezeichnung pruefen: getrimmt, hoechstens [`MAX_BEZEICHNUNG`] Zeichen, leer erlaubt.
pub(crate) fn bezeichnung_pruefen(text: &str) -> Ergebnis<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > MAX_BEZEICHNUNG {
        Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Die Bezeichnung darf höchstens {MAX_BEZEICHNUNG} Zeichen lang sein."),
        ))
    } else if text.chars().any(char::is_control) {
        Err(fehler(StatusCode::BAD_REQUEST, "Die Bezeichnung enthält unzulässige Zeichen."))
    } else {
        Ok(text)
    }
}

#[derive(Deserialize)]
pub struct StandAbfrage {
    pub(crate) stand: Option<u64>,
}

// --- Anlegen (mit Zugangscode) --------------------------------------------------------------

#[derive(Deserialize)]
pub struct NeueSitzung {
    zeichen: Vec<SpielZeichen>,
    modus: String,
    #[serde(default)]
    bezeichnung: String,
}

/// `POST /api/bingo/sitzung`: Spielsitzung anlegen; liefert das Leitungs-Token und die Kennung
/// (fuer die Uebersicht, die sich der Browser zusammen mit dem Leitungslink merkt).
pub async fn anlegen(State(z): State<Geteilt>, Json(a): Json<NeueSitzung>) -> Ergebnis<Response> {
    if !MODI.contains(&a.modus.as_str()) {
        return Err(fehler(StatusCode::BAD_REQUEST, "Unbekannter Modus."));
    }
    let bezeichnung = bezeichnung_pruefen(&a.bezeichnung)?;
    let zeichen = zeichen_rendern(&z, a.zeichen).await?;
    let (id, leitung) = neue_kennung()?;
    let sitzung = Sitzung { id, spielart: SPIELART.into(), modus: a.modus, bezeichnung };
    sitzung_speichern(&z, &sitzung, &leitung, &zeichen)?;
    log::info!("Bingo-Spielsitzung angelegt ({} Zeichen)", zeichen.len());
    Ok(Json(serde_json::json!({ "leitung": leitung, "id": sitzung.id })).into_response())
}

/// Neue Kennung und neues Leitungs-Token einer Spielsitzung.
pub(crate) fn neue_kennung() -> Ergebnis<(String, String)> {
    let leitung = neues_token().map_err(intern)?;
    let id = neues_token().map_err(intern)?[..ID_LAENGE].to_string();
    Ok((id, leitung))
}

/// Spielsitzung mit Zeichen speichern (Teilnahme-Token haengt am Leitungs-Token).
pub(crate) fn sitzung_speichern(
    z: &Geteilt,
    sitzung: &Sitzung,
    leitung: &str,
    zeichen: &[(String, String)],
) -> Ergebnis<()> {
    let teilnahme = teilnahme_token(leitung);
    z.db.bingo_anlegen(
        sitzung,
        leitung,
        &hash_hex(leitung.as_bytes()),
        &hash_hex(teilnahme.as_bytes()),
        jetzt(),
        zeichen,
    )
    .map_err(intern)
}

/// Zeichen einmal als Bild rendern (Name, Bild als Data-URL); gleiche Namen werden
/// unterschieden. Teilnehmer sehen so nie den Vorlagenkatalog. Rendert auf allen Kernen, denn die
/// Spielleitung wartet beim Anlegen darauf.
pub(crate) async fn zeichen_rendern(
    z: &Geteilt,
    zeichen: Vec<SpielZeichen>,
) -> Ergebnis<Vec<(String, String)>> {
    if zeichen.is_empty() || zeichen.len() > MAX_ZEICHEN {
        return Err(fehler(StatusCode::BAD_REQUEST, format!("Bitte 1 bis {MAX_ZEICHEN} Zeichen auswählen.")));
    }
    let z2 = z.clone();
    let bilder = tokio::task::spawn_blocking(move || -> Result<Vec<(String, String, String)>, String> {
        let fonts = z2.fonts();
        zeichen
            .par_iter()
            .map(|s| {
                let VorlageRef::Datei { pfad } = &s.vorlage else {
                    return Err("Blanko-Vorlagen eignen sich nicht für Online-Spiele.".to_string());
                };
                let pfad = im_ordner(&z2.konfig.vorlagen, pfad)?;
                let ordner = pfad
                    .parent()
                    .filter(|p| p.starts_with(&z2.konfig.vorlagen) && *p != z2.konfig.vorlagen.as_path())
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let bild = tz_befehle::miniatur(&pfad, BILD_PX, &fonts, &z2.cache)?;
                Ok((s.anzeigename(), ordner, bild))
            })
            .collect()
    })
    .await;
    let mut zeichen =
        bilder.map_err(|e| intern(e.to_string()))?.map_err(|e| fehler(StatusCode::BAD_REQUEST, e))?;
    eindeutige_namen(&mut zeichen);
    Ok(zeichen.into_iter().map(|(name, _, bild)| (name, bild)).collect())
}

// --- Leitung --------------------------------------------------------------------------------

#[derive(Serialize)]
struct TeilnehmerZeile {
    id: i64,
    name: String,
    aktiv: bool,
    uebernahme: bool,
    /// Hat eine Karte in der laufenden Runde.
    karte: bool,
    /// Felder mit gezogenem Zeichen (ohne Joker).
    treffer: usize,
    /// Felder mit Zeichen (ohne Joker).
    felder_anzahl: usize,
    markiert: usize,
    /// Markiert und gezogen.
    richtig: usize,
    /// Markiert, aber nicht gezogen.
    falsch: usize,
    /// Volle Reihe aus gezogenen Zeichen (auch wenn nicht markiert).
    gewonnen: bool,
    /// Eine volle Reihe ist richtig markiert: ein Bingo-Ruf waere gueltig.
    bingo_markiert: bool,
    /// Karte fuer die Kontrolle im Meldungs-Fenster.
    felder: Vec<Option<usize>>,
    markierte: Vec<usize>,
}

#[derive(Serialize)]
struct RundenAnsicht {
    nr: i64,
    groesse: usize,
    joker: bool,
    laeuft: bool,
    /// Zeichen-Nummern der Runde (Zugreihenfolge ist geheim; hier sortiert).
    zeichen: Vec<usize>,
    gezogen: Vec<usize>,
}

#[derive(Serialize)]
struct MeldungZeile {
    id: i64,
    teilnehmer: i64,
    name: String,
    nach_ziehung: usize,
    gueltig: bool,
}

#[derive(Serialize)]
pub struct LeitungAnsicht {
    stand: u64,
    /// Kennung fuer die Uebersicht (der Browser merkt sich dazu den Leitungslink).
    id: String,
    modus: String,
    bezeichnung: String,
    teilnahme: String,
    teilnehmer: Vec<TeilnehmerZeile>,
    runde: Option<RundenAnsicht>,
    meldungen: Vec<MeldungZeile>,
    max_teilnehmer: usize,
    /// Oeffentliche Adresse fuer den Teilnahme-Link (`APP_URL`), sonst `null`.
    app_url: Option<String>,
}

fn leitung_ansicht(z: &Geteilt, s: &Sitzung, token: &str, stand: u64) -> Result<LeitungAnsicht, String> {
    let runde = z.db.runde_aktuell(&s.id)?;
    let karten: HashMap<i64, Karte> = match &runde {
        Some(r) => z.db.karten(r.id)?.into_iter().map(|k| (k.teilnehmer_id, k)).collect(),
        None => HashMap::new(),
    };
    let gezogen: HashSet<usize> = runde.iter().flat_map(|r| r.gezogene().iter().copied()).collect();
    let groesse = runde.as_ref().map_or(0, |r| r.groesse);
    let teilnehmer =
        z.db.teilnehmer_liste(&s.id)?
            .into_iter()
            .map(|t| {
                let k = karten.get(&t.id);
                TeilnehmerZeile {
                    karte: k.is_some(),
                    treffer: k.map_or(0, |k| treffer(k, &gezogen)),
                    felder_anzahl: k.map_or(0, |k| k.felder.iter().flatten().count()),
                    markiert: k.map_or(0, |k| k.markiert.len()),
                    richtig: k.map_or(0, |k| k.markiert.len().saturating_sub(falsch_markiert(k, &gezogen))),
                    falsch: k.map_or(0, |k| falsch_markiert(k, &gezogen)),
                    gewonnen: k.is_some_and(|k| gewonnen(k, groesse, &gezogen)),
                    bingo_markiert: k.is_some_and(|k| gueltiges_bingo(k, groesse, &gezogen)),
                    felder: k.map(|k| k.felder.clone()).unwrap_or_default(),
                    markierte: k.map(|k| k.markiert.clone()).unwrap_or_default(),
                    id: t.id,
                    name: t.name,
                    aktiv: t.aktiv,
                    uebernahme: t.uebernahme,
                }
            })
            .collect();
    let meldungen = match &runde {
        Some(r) => {
            z.db.meldungen(r.id)?
                .into_iter()
                .map(|m| MeldungZeile {
                    id: m.id,
                    teilnehmer: m.teilnehmer_id,
                    name: m.name,
                    nach_ziehung: m.nach_ziehung,
                    gueltig: m.gueltig,
                })
                .collect()
        }
        None => Vec::new(),
    };
    Ok(LeitungAnsicht {
        stand,
        id: s.id.clone(),
        modus: s.modus.clone(),
        bezeichnung: s.bezeichnung.clone(),
        teilnahme: teilnahme_token(token),
        teilnehmer,
        runde: runde.map(|r| {
            let mut zeichen = r.reihenfolge.clone();
            zeichen.sort_unstable();
            RundenAnsicht {
                nr: r.nr,
                groesse: r.groesse,
                joker: r.joker,
                laeuft: r.laeuft,
                gezogen: r.gezogene().to_vec(),
                zeichen,
            }
        }),
        meldungen,
        max_teilnehmer: MAX_TEILNEHMER,
        app_url: z.konfig.app_url.clone(),
    })
}

/// `GET /api/bingo/leitung?stand=n`
pub async fn leitung_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<LeitungAnsicht>> {
    let (s, token) = leitung(&z, &headers)?;
    if q.stand.is_none() {
        z.db.bingo_leitung_nachtragen(&s.id, &token).map_err(intern)?;
    }
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    // Nach dem Warten neu lesen: die Sitzung kann inzwischen beendet sein
    let s =
        z.db.bingo_per_leitung(&hash_hex(token.as_bytes())).map_err(intern)?.ok_or_else(nicht_gefunden)?;
    leitung_ansicht(&z, &s, &token, stand).map(Json).map_err(intern)
}

#[derive(Serialize)]
pub struct ZeichenZeile {
    pub(crate) nr: usize,
    pub(crate) name: Option<String>,
    pub(crate) bild: String,
}

/// `GET /api/bingo/leitung/zeichen`: alle Zeichen mit Namen und Bild.
pub async fn leitung_zeichen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
) -> Ergebnis<Json<Vec<ZeichenZeile>>> {
    let (s, _) = leitung(&z, &headers)?;
    let liste = z.db.bingo_zeichen(&s.id).map_err(intern)?;
    Ok(Json(liste.into_iter().map(|(nr, name, bild)| ZeichenZeile { nr, name: Some(name), bild }).collect()))
}

#[derive(Deserialize)]
#[serde(tag = "aktion", rename_all = "snake_case")]
pub enum Aktion {
    Modus { modus: String },
    Bezeichnung { bezeichnung: String },
    Entfernen { teilnehmer: i64 },
    Uebernahme { teilnehmer: i64, erlauben: bool },
    Starten { groesse: usize, joker: bool, zeichen: Vec<usize> },
    Ziehen,
    RundeBeenden,
    SitzungBeenden,
}

/// Neue Runde: Karten fuer alle Teilnehmer, Zugreihenfolge geheim.
fn runde_starten(z: &Geteilt, s: &Sitzung, groesse: usize, joker: bool, zeichen: Vec<usize>) -> Ergebnis<()> {
    let (min, max) = grenzen::BINGO_FELD;
    if !(min as usize..=max as usize).contains(&groesse) {
        return Err(fehler(StatusCode::BAD_REQUEST, format!("Feldgröße {min} bis {max}.")));
    }
    let vorherige = z.db.runde_aktuell(&s.id).map_err(intern)?;
    if vorherige.as_ref().is_some_and(|r| r.laeuft) {
        return Err(fehler(StatusCode::CONFLICT, "Bitte zuerst die laufende Runde beenden."));
    }
    let anzahl = z.db.bingo_zeichen_namen(&s.id).map_err(intern)?.len();
    let mut auswahl: Vec<usize> = zeichen.into_iter().filter(|&n| n < anzahl).collect();
    auswahl.sort_unstable();
    auswahl.dedup();
    let teilnehmer = z.db.teilnehmer_liste(&s.id).map_err(intern)?;
    if teilnehmer.is_empty() {
        return Err(fehler(StatusCode::CONFLICT, "Es ist noch niemand beigetreten."));
    }
    let feld = BingoFeld { groesse, joker: joker && groesse % 2 == 1 };
    let auslosung = lose_karten(auswahl.len(), feld, teilnehmer.len(), zufallszahl()?)
        .map_err(|e| fehler(StatusCode::BAD_REQUEST, e.to_string()))?;
    let karten: Vec<(i64, Vec<Option<usize>>)> = teilnehmer
        .iter()
        .zip(auslosung.karten)
        .map(|(t, k)| (t.id, k.felder.into_iter().map(|f| f.map(|i| auswahl[i])).collect()))
        .collect();
    let mut reihenfolge = auswahl;
    Zufall::new(zufallszahl()?).mische(&mut reihenfolge);
    let runde = Runde {
        id: 0,
        nr: vorherige.map_or(1, |r| r.nr + 1),
        groesse,
        joker: feld.joker,
        reihenfolge,
        gezogen: 0,
        laeuft: true,
    };
    z.db.runde_anlegen(&s.id, &runde, &karten).map_err(intern)?;
    log::info!("Bingo-Runde {} gestartet ({} Teilnehmer)", runde.nr, karten.len());
    Ok(())
}

fn aktion_ausfuehren(z: &Geteilt, s: &Sitzung, a: Aktion) -> Ergebnis<()> {
    match a {
        Aktion::Modus { modus } => {
            if !MODI.contains(&modus.as_str()) {
                return Err(fehler(StatusCode::BAD_REQUEST, "Unbekannter Modus."));
            }
            z.db.bingo_modus(&s.id, &modus).map_err(intern)
        }
        Aktion::Bezeichnung { bezeichnung } => {
            z.db.bingo_bezeichnung(&s.id, &bezeichnung_pruefen(&bezeichnung)?).map_err(intern)
        }
        Aktion::Entfernen { teilnehmer } => {
            z.db.teilnehmer_entfernen(&s.id, teilnehmer).map(|_| ()).map_err(intern)
        }
        Aktion::Uebernahme { teilnehmer, erlauben } => {
            z.db.uebernahme_entscheiden(&s.id, teilnehmer, erlauben).map(|_| ()).map_err(intern)
        }
        Aktion::Starten { groesse, joker, zeichen } => runde_starten(z, s, groesse, joker, zeichen),
        Aktion::Ziehen => {
            let r = z.db.runde_aktuell(&s.id).map_err(intern)?;
            let Some(r) = r.filter(|r| r.laeuft) else {
                return Err(fehler(StatusCode::CONFLICT, "Es läuft keine Runde."));
            };
            if z.db.runde_ziehen(&r).map_err(intern)? {
                Ok(())
            } else {
                Err(fehler(StatusCode::CONFLICT, "Alle Zeichen sind gezogen."))
            }
        }
        Aktion::RundeBeenden => match z.db.runde_aktuell(&s.id).map_err(intern)? {
            Some(r) => z.db.runde_beenden(r.id).map_err(intern),
            None => Ok(()),
        },
        Aktion::SitzungBeenden => {
            sitzung_loeschen(z, &s.id).map_err(intern)?;
            log::info!("Bingo-Spielsitzung beendet und geloescht");
            Ok(())
        }
    }
}

/// `POST /api/bingo/leitung/aktion`
pub async fn leitung_aktion(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(a): Json<Aktion>,
) -> Ergebnis<Response> {
    let (s, _) = leitung(&z, &headers)?;
    let ende = matches!(a, Aktion::SitzungBeenden);
    aktion_ausfuehren(&z, &s, a)?;
    if !ende {
        geaendert(&z, &s.id);
    }
    Ok(ok())
}

#[derive(Deserialize)]
pub struct QrAnfrage {
    pub(crate) text: String,
}

/// `POST /api/bingo/leitung/qr`: QR-Code (SVG) fuer den Teilnahme-Link.
pub async fn leitung_qr(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(a): Json<QrAnfrage>,
) -> Ergebnis<Response> {
    leitung(&z, &headers)?;
    qr_antwort(&a)
}

/// QR-Code (SVG) als Antwort `{ "svg": ... }`.
pub(crate) fn qr_antwort(a: &QrAnfrage) -> Ergebnis<Response> {
    if a.text.len() > MAX_QR_TEXT {
        return Err(fehler(StatusCode::BAD_REQUEST, "Text zu lang."));
    }
    let code =
        qrcode::QrCode::new(a.text.as_bytes()).map_err(|e| fehler(StatusCode::BAD_REQUEST, e.to_string()))?;
    let svg = code.render::<qrcode::render::svg::Color>().min_dimensions(QR_PX, QR_PX).build();
    Ok(Json(serde_json::json!({ "svg": svg })).into_response())
}

// --- Teilnehmer -----------------------------------------------------------------------------

#[derive(Serialize)]
struct Ich {
    name: String,
    /// `wartend` (spielt ab der naechsten Runde), `aktiv` oder `uebernahme` (wartet auf die Leitung).
    status: &'static str,
}

#[derive(Serialize)]
struct GezogenZeile {
    nr: usize,
    name: String,
}

#[derive(Serialize)]
struct SpielerRunde {
    nr: i64,
    groesse: usize,
    laeuft: bool,
    felder: Vec<Option<usize>>,
    markiert: Vec<usize>,
    anzahl_gezogen: usize,
    /// Nur im Modus „verteilt“: gezogene Zeichen mit Namen (neueste zuletzt).
    gezogen: Option<Vec<GezogenZeile>>,
    /// Ergebnis der letzten eigenen Bingo-Meldung.
    meldung: Option<bool>,
}

#[derive(Serialize)]
pub struct SpielerAnsicht {
    stand: u64,
    modus: String,
    ich: Option<Ich>,
    /// Es laeuft eine Runde (auch wenn ich erst ab der naechsten mitspiele).
    runde_laeuft: bool,
    runde: Option<SpielerRunde>,
    mitspieler: usize,
}

fn spieler_ansicht(z: &Geteilt, s: &Sitzung, headers: &HeaderMap, stand: u64) -> Ergebnis<SpielerAnsicht> {
    let geraet = geraet(z, headers, s)?;
    let runde = z.db.runde_aktuell(&s.id).map_err(intern)?;
    let mitspieler = z.db.teilnehmer_liste(&s.id).map_err(intern)?.len();
    let ich = geraet.as_ref().map(|g| match g {
        Geraet::Teilnehmer(t) => {
            Ich { name: t.name.clone(), status: if t.aktiv { "aktiv" } else { "wartend" } }
        }
        Geraet::WartetAufUebernahme(t) => Ich { name: t.name.clone(), status: "uebernahme" },
    });
    let mut ansicht = SpielerAnsicht {
        stand,
        modus: s.modus.clone(),
        ich,
        runde_laeuft: runde.as_ref().is_some_and(|r| r.laeuft),
        runde: None,
        mitspieler,
    };
    let (Some(Geraet::Teilnehmer(t)), Some(r)) = (geraet, runde) else { return Ok(ansicht) };
    let Some(karte) = z.db.karte(r.id, t.id).map_err(intern)? else { return Ok(ansicht) };
    let gezogen = if s.modus == MODUS_VERTEILT {
        let namen = z.db.bingo_zeichen_namen(&s.id).map_err(intern)?;
        Some(
            r.gezogene()
                .iter()
                .map(|&nr| GezogenZeile { nr, name: namen.get(nr).cloned().unwrap_or_default() })
                .collect(),
        )
    } else {
        None
    };
    let meldung =
        z.db.meldungen(r.id)
            .map_err(intern)?
            .into_iter()
            .rev()
            .find(|m| m.teilnehmer_id == t.id)
            .map(|m| m.gueltig);
    ansicht.runde = Some(SpielerRunde {
        nr: r.nr,
        groesse: r.groesse,
        laeuft: r.laeuft,
        felder: karte.felder,
        markiert: karte.markiert,
        anzahl_gezogen: r.gezogen,
        gezogen,
        meldung,
    });
    Ok(ansicht)
}

/// `GET /api/bingo/spieler?stand=n`
pub async fn spieler_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<SpielerAnsicht>> {
    let s = teilnahme(&z, &headers)?;
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    let s = teilnahme(&z, &headers)?;
    spieler_ansicht(&z, &s, &headers, stand).map(Json)
}

/// `GET /api/bingo/spieler/bilder`: Bilder der Zeichen, ohne Namen (die Namen zu erkennen ist
/// das Spiel). Nur fuer beigetretene Teilnehmer.
pub async fn spieler_bilder(
    State(z): State<Geteilt>,
    headers: HeaderMap,
) -> Ergebnis<Json<Vec<ZeichenZeile>>> {
    let s = teilnahme(&z, &headers)?;
    spieler(&z, &headers, &s)?;
    let liste = z.db.bingo_zeichen(&s.id).map_err(intern)?;
    Ok(Json(liste.into_iter().map(|(nr, _, bild)| ZeichenZeile { nr, name: None, bild }).collect()))
}

#[derive(Deserialize)]
pub struct Beitritt {
    name: String,
}

/// `POST /api/bingo/beitreten`: mit Namen beitreten oder einen Namen auf diesem Geraet
/// uebernehmen (dann entscheidet die Leitung).
pub async fn beitreten(
    State(z): State<Geteilt>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(b): Json<Beitritt>,
) -> Ergebnis<Response> {
    let adresse = zugang::adresse(&z, &headers, Some(peer));
    if z.fehlversuche.gesperrt(&adresse) {
        return Err(fehler(
            StatusCode::TOO_MANY_REQUESTS,
            "Zu viele Fehlversuche. Bitte später erneut versuchen.",
        ));
    }
    // Falsche Tokens zaehlen wie falsche Zugangscodes (kein Durchprobieren)
    let s = teilnahme(&z, &headers).inspect_err(|_| z.fehlversuche.merken(&adresse))?;
    let name = name_pruefen(&b.name).map_err(|e| fehler(StatusCode::BAD_REQUEST, e))?;
    if let Some(Geraet::Teilnehmer(t)) = geraet(&z, &headers, &s)? {
        if t.name.eq_ignore_ascii_case(&name) {
            let status = if t.aktiv { "aktiv" } else { "wartend" };
            return Ok(Json(serde_json::json!({ "status": status })).into_response());
        }
    }
    let token = neues_token().map_err(intern)?;
    let hash = hash_hex(token.as_bytes());
    let status = match z.db.teilnehmer_per_name(&s.id, &name).map_err(intern)? {
        Some(t) => {
            z.db.uebernahme_anfragen(t.id, &hash).map_err(intern)?;
            "uebernahme"
        }
        None => {
            if z.db.teilnehmer_liste(&s.id).map_err(intern)?.len() >= MAX_TEILNEHMER {
                return Err(fehler(StatusCode::CONFLICT, "Diese Spielsitzung ist voll."));
            }
            z.db.teilnehmer_anlegen(&s.id, &name, &hash, jetzt()).map_err(intern)?;
            "wartend"
        }
    };
    geaendert(&z, &s.id);
    let mut antwort = Json(serde_json::json!({ "status": status })).into_response();
    antwort.headers_mut().insert(header::SET_COOKIE, geraet_cookie(&z, &token));
    Ok(antwort)
}

/// Laufende Runde und Karte des Teilnehmers.
fn meine_karte(z: &Geteilt, s: &Sitzung, t: &Teilnehmer) -> Ergebnis<(Runde, Karte)> {
    let r = z.db.runde_aktuell(&s.id).map_err(intern)?.filter(|r| r.laeuft);
    let Some(r) = r else { return Err(fehler(StatusCode::CONFLICT, "Es läuft keine Runde.")) };
    match z.db.karte(r.id, t.id).map_err(intern)? {
        Some(k) => Ok((r, k)),
        None => Err(fehler(StatusCode::CONFLICT, "Du spielst ab der nächsten Runde mit.")),
    }
}

#[derive(Deserialize)]
pub struct Markieren {
    feld: usize,
}

/// `POST /api/bingo/spieler/markieren`: Feld an- oder abhaken.
pub async fn markieren(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(m): Json<Markieren>,
) -> Ergebnis<Response> {
    let s = teilnahme(&z, &headers)?;
    let t = spieler(&z, &headers, &s)?;
    let (r, mut k) = meine_karte(&z, &s, &t)?;
    if k.felder.get(m.feld).copied().flatten().is_none() {
        return Err(fehler(StatusCode::BAD_REQUEST, "Dieses Feld lässt sich nicht markieren."));
    }
    if let Some(pos) = k.markiert.iter().position(|&f| f == m.feld) {
        k.markiert.remove(pos);
    } else if k.markiert.len() >= r.gezogen {
        // Nie mehr Markierungen als Ziehungen: verraet nichts darueber, WAS gezogen wurde
        return Err(fehler(
            StatusCode::CONFLICT,
            format!(
                "Es wurden erst {} Zeichen gezogen – du kannst nicht mehr Felder markieren. Prüfe deine Markierungen.",
                r.gezogen
            ),
        ));
    } else {
        k.markiert.push(m.feld);
    }
    z.db.karte_markieren(r.id, t.id, &k.markiert).map_err(intern)?;
    geaendert(&z, &s.id);
    Ok(ok())
}

/// `POST /api/bingo/spieler/bingo`: Bingo melden; der Server prueft gegen die Ziehungen.
pub async fn bingo_melden(State(z): State<Geteilt>, headers: HeaderMap) -> Ergebnis<Response> {
    let s = teilnahme(&z, &headers)?;
    let t = spieler(&z, &headers, &s)?;
    let (r, k) = meine_karte(&z, &s, &t)?;
    let gezogen: HashSet<usize> = r.gezogene().iter().copied().collect();
    let gueltig = gueltiges_bingo(&k, r.groesse, &gezogen);
    z.db.meldung_anlegen(&r, t.id, gueltig, jetzt()).map_err(intern)?;
    log::info!("Bingo-Meldung in Runde {}: {}", r.nr, if gueltig { "gueltig" } else { "ungueltig" });
    geaendert(&z, &s.id);
    Ok(Json(serde_json::json!({ "gueltig": gueltig })).into_response())
}

/// Spielsitzungen ohne Aktivitaet seit [`INAKTIV_TAGE`] loeschen (samt Live-Zaehlern).
pub fn aufraeumen(z: &Basis) -> Result<usize, String> {
    let ids = z.db.bingo_aufraeumen(jetzt() - INAKTIV_TAGE * SEKUNDEN_JE_TAG)?;
    for id in &ids {
        z.bingo.entfernen(id);
    }
    Ok(ids.len())
}

// --- Uebersicht (mit Zugangscode) ------------------------------------------------------------

#[derive(Serialize)]
pub struct Uebersicht {
    sitzungen: Vec<SitzungInfo>,
    /// Tage ohne Aktivitaet bis zum automatischen Loeschen.
    inaktiv_tage: i64,
}

/// `GET /api/bingo/sitzungen`: alle Spielsitzungen (ohne Links).
pub async fn uebersicht(State(z): State<Geteilt>) -> Ergebnis<Json<Uebersicht>> {
    let sitzungen = z.db.bingo_liste().map_err(intern)?;
    Ok(Json(Uebersicht { sitzungen, inaktiv_tage: INAKTIV_TAGE }))
}

/// `GET /api/bingo/sitzungen/{id}/leitung`: Leitungs-Token, damit die Uebersicht jede Sitzung
/// oeffnen kann, auch auf einem anderen Geraet als dem, auf dem sie angelegt wurde.
pub async fn uebersicht_leitung(State(z): State<Geteilt>, Path(id): Path<String>) -> Ergebnis<Response> {
    match z.db.bingo_leitung_token(&id).map_err(intern)? {
        Some(Some(leitung)) => Ok(Json(serde_json::json!({ "leitung": leitung })).into_response()),
        Some(None) => Err(fehler(
            StatusCode::NOT_FOUND,
            "Der Leitungslink dieser Spielsitzung ist dem Server nicht bekannt. Öffne sie einmal über den \
             ursprünglichen Leitungslink, danach geht es auch hier.",
        )),
        None => Err(nicht_gefunden()),
    }
}

/// `DELETE /api/bingo/sitzungen/{id}`: Spielsitzung aus der Uebersicht loeschen.
pub async fn uebersicht_loeschen(State(z): State<Geteilt>, Path(id): Path<String>) -> Ergebnis<Response> {
    if sitzung_loeschen(&z, &id).map_err(intern)? {
        log::info!("Bingo-Spielsitzung ueber die Uebersicht geloescht");
        Ok(ok())
    } else {
        Err(nicht_gefunden())
    }
}

/// Online-Bingo: Spielsitzung mit Zeichen-Pool, Teilnehmern und Runden.
pub const SCHEMA: &str = "CREATE TABLE bingo_sitzung (
        id             TEXT PRIMARY KEY,
        leitung_hash   TEXT NOT NULL UNIQUE,
        teilnahme_hash TEXT NOT NULL UNIQUE,
        modus          TEXT NOT NULL,
        angelegt       INTEGER NOT NULL,
        aktiv          INTEGER NOT NULL
    );
    CREATE INDEX bingo_sitzung_aktiv ON bingo_sitzung(aktiv);
    CREATE TABLE bingo_zeichen (
        sitzung_id TEXT NOT NULL REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        nr         INTEGER NOT NULL,
        name       TEXT NOT NULL,
        bild       TEXT NOT NULL,
        PRIMARY KEY (sitzung_id, nr)
    );
    CREATE TABLE bingo_teilnehmer (
        id              INTEGER PRIMARY KEY,
        sitzung_id      TEXT NOT NULL REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        name            TEXT NOT NULL COLLATE NOCASE,
        geraet_hash     TEXT UNIQUE,
        uebernahme_hash TEXT UNIQUE,
        aktiv           INTEGER NOT NULL DEFAULT 0,
        angelegt        INTEGER NOT NULL,
        UNIQUE (sitzung_id, name)
    );
    CREATE TABLE bingo_runde (
        id          INTEGER PRIMARY KEY,
        sitzung_id  TEXT NOT NULL REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        nr          INTEGER NOT NULL,
        groesse     INTEGER NOT NULL,
        joker       INTEGER NOT NULL,
        reihenfolge TEXT NOT NULL,
        gezogen     INTEGER NOT NULL DEFAULT 0,
        laeuft      INTEGER NOT NULL DEFAULT 1
    );
    CREATE INDEX bingo_runde_sitzung ON bingo_runde(sitzung_id, nr);
    CREATE TABLE bingo_karte (
        runde_id      INTEGER NOT NULL REFERENCES bingo_runde(id) ON DELETE CASCADE,
        teilnehmer_id INTEGER NOT NULL REFERENCES bingo_teilnehmer(id) ON DELETE CASCADE,
        felder        TEXT NOT NULL,
        markiert      TEXT NOT NULL DEFAULT '[]',
        PRIMARY KEY (runde_id, teilnehmer_id)
    );
    CREATE TABLE bingo_meldung (
        id            INTEGER PRIMARY KEY,
        runde_id      INTEGER NOT NULL REFERENCES bingo_runde(id) ON DELETE CASCADE,
        teilnehmer_id INTEGER NOT NULL REFERENCES bingo_teilnehmer(id) ON DELETE CASCADE,
        nach_ziehung  INTEGER NOT NULL,
        gueltig       INTEGER NOT NULL,
        zeitpunkt     INTEGER NOT NULL
    );";

/// Spielart je Sitzung: Vorbereitung fuer weitere Online-Spiele (bisher nur Bingo).
pub const SPIELART_SCHEMA: &str =
    "ALTER TABLE bingo_sitzung ADD COLUMN spielart TEXT NOT NULL DEFAULT 'bingo'";

/// Bezeichnung je Sitzung fuer die Uebersicht (bestehende Sitzungen: leer).
pub const BEZEICHNUNG_SCHEMA: &str =
    "ALTER TABLE bingo_sitzung ADD COLUMN bezeichnung TEXT NOT NULL DEFAULT ''";

/// Leitungs-Token je Sitzung, damit die Uebersicht (mit Zugangscode) jede Sitzung oeffnen kann.
/// Bestehende Sitzungen: leer, bis die Leitung sie einmal mit ihrem Link oeffnet.
pub const LEITUNG_SCHEMA: &str = "ALTER TABLE bingo_sitzung ADD COLUMN leitung_token TEXT";

/// Routen des Online-Bingos: (mit Anmeldung, ohne Anmeldung). Die Leitung weist sich per
/// Token im Header aus, Teilnehmer per Link-Token und Geraete-Cookie. Die gemeinsame
/// Sitzungs-Uebersicht aller Online-Spiele kommt aus [`sitzungen_routen`].
pub fn routen(z: Geteilt) -> (Router, Router) {
    let geschuetzt = Router::new().route("/api/bingo/sitzung", post(anlegen)).with_state(z.clone());
    let oeffentlich = Router::new()
        .route("/api/bingo/leitung", get(leitung_lesen))
        .route("/api/bingo/leitung/zeichen", get(leitung_zeichen))
        .route("/api/bingo/leitung/aktion", post(leitung_aktion))
        .route("/api/bingo/leitung/qr", post(leitung_qr))
        .route("/api/bingo/beitreten", post(beitreten))
        .route("/api/bingo/spieler", get(spieler_lesen))
        .route("/api/bingo/spieler/bilder", get(spieler_bilder))
        .route("/api/bingo/spieler/markieren", post(markieren))
        .route("/api/bingo/spieler/bingo", post(bingo_melden))
        .with_state(z);
    (geschuetzt, oeffentlich)
}

/// Gemeinsame Uebersicht der Spielsitzungen aller Online-Spiele (nur mit Anmeldung).
pub fn sitzungen_routen(z: Geteilt) -> Router {
    Router::new()
        .route("/api/bingo/sitzungen", get(uebersicht))
        .route("/api/bingo/sitzungen/{id}", axum::routing::delete(uebersicht_loeschen))
        .route("/api/bingo/sitzungen/{id}/leitung", get(uebersicht_leitung))
        .with_state(z)
}

/// Aufraeumen mit Log-Zeile (stuendlich aus dem Server-Rahmen).
pub fn aufraeumen_melden(z: &Basis) {
    match aufraeumen(z) {
        Ok(n) if n > 0 => log::info!("{n} inaktive Bingo-Spielsitzung(en) geloescht"),
        Ok(_) => {}
        Err(e) => log::error!("{e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_werden_bereinigt() {
        assert_eq!(name_pruefen("  Anna   Maria ").unwrap(), "Anna Maria");
        assert!(name_pruefen("   ").is_err());
        assert!(name_pruefen(&"x".repeat(MAX_NAME + 1)).is_err());
        assert!(name_pruefen("a\u{7}b").is_err());
    }

    #[test]
    fn bezeichnung_darf_leer_sein() {
        assert_eq!(bezeichnung_pruefen("  ").unwrap(), "");
        assert_eq!(bezeichnung_pruefen(" Ausbildung  12.01. ").unwrap(), "Ausbildung 12.01.");
        assert!(bezeichnung_pruefen(&"x".repeat(MAX_BEZEICHNUNG + 1)).is_err());
        assert!(bezeichnung_pruefen("a\u{7}b").is_err());
    }

    fn karte(felder: Vec<Option<usize>>, markiert: Vec<usize>) -> Karte {
        Karte { teilnehmer_id: 1, felder, markiert }
    }

    #[test]
    fn bingo_braucht_markierte_und_gezogene_reihe() {
        // 3 x 3 mit Joker in der Mitte; erste Reihe: Zeichen 0, 1, 2
        let felder = vec![Some(0), Some(1), Some(2), Some(3), None, Some(4), Some(5), Some(6), Some(7)];
        let gezogen: HashSet<usize> = [0, 1, 2].into();
        assert!(!gueltiges_bingo(&karte(felder.clone(), vec![]), 3, &gezogen), "ohne Markierung kein Bingo");
        assert!(gewonnen(&karte(felder.clone(), vec![]), 3, &gezogen), "Leitung sieht: Bingo möglich");
        assert!(gueltiges_bingo(&karte(felder.clone(), vec![0, 1, 2]), 3, &gezogen));
        let nur_zwei: HashSet<usize> = [0, 1].into();
        assert!(!gueltiges_bingo(&karte(felder.clone(), vec![0, 1, 2]), 3, &nur_zwei), "falsch markiert");
        // Diagonale ueber den Joker: Felder 0 und 8 markiert und gezogen
        let diag: HashSet<usize> = [0, 7].into();
        assert!(gueltiges_bingo(&karte(felder.clone(), vec![0, 8]), 3, &diag));
        assert_eq!(
            treffer(&karte(felder.clone(), vec![]), &HashSet::new()),
            0,
            "Joker zählt nicht als Treffer"
        );
        assert_eq!(falsch_markiert(&karte(felder, vec![0, 3]), &nur_zwei), 1);
    }

    #[test]
    fn gleiche_namen_werden_unterschieden() {
        let z = |n: &str, o: &str| (n.to_string(), o.to_string(), String::new());
        let mut liste =
            vec![z("Trupp", "FW"), z("trupp", "THW"), z("Zug", "FW"), z("Gruppe", "A"), z("Gruppe", "A")];
        eindeutige_namen(&mut liste);
        let namen: Vec<&str> = liste.iter().map(|(n, _, _)| n.as_str()).collect();
        assert_eq!(namen, ["Trupp (FW)", "trupp (THW)", "Zug", "Gruppe (A)", "Gruppe (A) (2)"]);
    }

    #[test]
    fn teilnahme_token_haengt_am_leitungs_token() {
        assert_eq!(teilnahme_token("abc"), teilnahme_token("abc"));
        assert_ne!(teilnahme_token("abc"), teilnahme_token("abd"));
        assert_ne!(teilnahme_token("abc"), "abc");
    }
}
