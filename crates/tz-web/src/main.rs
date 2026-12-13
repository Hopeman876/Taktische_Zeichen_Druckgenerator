//! Web-Server des Taktische Zeichen Druckgenerators: dieselbe Oberflaeche wie die Desktop-App,
//! im Browser, fuer den Betrieb in einem Container (Docker, Dockhand auf der Synology).
//!
//! ```text
//! tz-web           Server starten (Einstellungen ueber Umgebungsvariablen, siehe konfig.rs)
//! tz-web health    Healthcheck fuer Docker: fragt /api/health auf 127.0.0.1 ab (Exit-Code 0/1)
//! tz-web selbsttest  Funktionsprobe beim Docker-Build (SQLite, Schriften, PDF, Zeitzone)
//! ```

mod befehle;
mod bingo;
mod dateien;
mod db;
mod db_bingo;
mod konfig;
mod selbsttest;
mod zugang;
mod zustand;

use std::convert::Infallible;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::{Stream, StreamExt};
use tower_http::services::{ServeDir, ServeFile};

use crate::db::Db;
use crate::konfig::Konfig;
use crate::zustand::{Geteilt, Zustand};

/// Groesste Anfrage (Auftraege mit vielen Zeichen) in Bytes.
const MAX_ANFRAGE_BYTES: usize = 16 * 1024 * 1024;
/// Abstand der Aufraeum-Laeufe (Sitzungen, Exporte, Bingo-Spielsitzungen).
const AUFRAEUMEN_ALLE: Duration = Duration::from_secs(3600);
/// Zeitlimit der Healthcheck-Abfrage.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(4);
/// Inhalt der Sicherheits-Header. `style-src 'unsafe-inline'` braucht die Oberflaeche fuer
/// dynamische Groessen (Svelte `style:`), `data:` fuer die als Data-URL gelieferten Vorschauen.
const CSP: &str = "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; \
                   font-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; \
                   form-action 'self'; object-src 'none'";
const SICHERHEITS_HEADER: [(&str, &str); 5] = [
    ("content-security-policy", CSP),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    ("x-frame-options", "DENY"),
    ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
];

async fn sicherheits_header(request: Request, next: Next) -> Response {
    let ist_api = request.uri().path().starts_with("/api/");
    let mut antwort = next.run(request).await;
    let h = antwort.headers_mut();
    for (name, wert) in SICHERHEITS_HEADER {
        h.insert(HeaderName::from_static(name), HeaderValue::from_static(wert));
    }
    if ist_api && !h.contains_key(header::CACHE_CONTROL) {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    antwort
}

/// `GET /api/health`: Datenbank und Vorlagenordner erreichbar? Ohne Anmeldung.
async fn health(State(z): State<Geteilt>) -> Response {
    let version = konfig::version_text();
    let fehler = match z.db.pruefen() {
        Err(e) => Some(e),
        Ok(()) if !z.konfig.vorlagen.is_dir() => {
            Some(format!("Vorlagenordner {} fehlt", z.konfig.vorlagen.display()))
        }
        Ok(()) => None,
    };
    match fehler {
        None => Json(serde_json::json!({ "status": "ok", "version": version })).into_response(),
        Some(grund) => {
            log::error!("Healthcheck: {grund}");
            (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({ "status": "fehler", "grund": grund })))
                .into_response()
        }
    }
}

/// `GET /api/fortschritt`: Export-Fortschritt als Server-Sent Events.
async fn fortschritt(State(z): State<Geteilt>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = BroadcastStream::new(z.fortschritt.subscribe())
        .filter_map(|m| m.ok())
        .map(|json| Ok(Event::default().data(json)));
    Sse::new(stream).keep_alive(KeepAlive::default())
}

pub fn router(z: Geteilt) -> Router {
    let geschuetzt = Router::new()
        .route("/api/befehl/{name}", post(befehle::handler))
        .route("/api/fortschritt", get(fortschritt))
        .route("/api/download", get(dateien::download))
        .route("/api/bingo/sitzung", post(bingo::anlegen))
        .route_layer(middleware::from_fn_with_state(z.clone(), zugang::pflicht));
    let statisch = ServeDir::new(&z.konfig.statisch)
        .not_found_service(ServeFile::new(z.konfig.statisch.join("index.html")));
    Router::new()
        .route("/api/health", get(health))
        .route("/api/sitzung", get(zugang::sitzung))
        .route("/api/anmelden", post(zugang::anmelden))
        .route("/api/abmelden", post(zugang::abmelden))
        // Online-Bingo: Leitung per Token im Header, Teilnehmer per Link-Token und Geraete-Cookie
        .route("/api/bingo/leitung", get(bingo::leitung_lesen))
        .route("/api/bingo/leitung/zeichen", get(bingo::leitung_zeichen))
        .route("/api/bingo/leitung/aktion", post(bingo::leitung_aktion))
        .route("/api/bingo/leitung/qr", post(bingo::leitung_qr))
        .route("/api/bingo/beitreten", post(bingo::beitreten))
        .route("/api/bingo/spieler", get(bingo::spieler_lesen))
        .route("/api/bingo/spieler/bilder", get(bingo::spieler_bilder))
        .route("/api/bingo/spieler/markieren", post(bingo::markieren))
        .route("/api/bingo/spieler/bingo", post(bingo::bingo_melden))
        .merge(geschuetzt)
        .fallback_service(statisch)
        .layer(DefaultBodyLimit::max(MAX_ANFRAGE_BYTES))
        .layer(middleware::from_fn(sicherheits_header))
        .with_state(z)
}

/// Aufraeumen beim Start und danach stuendlich.
fn aufraeumen(z: &Geteilt) {
    match z.db.aufraeumen(zugang::jetzt()) {
        Ok(n) if n > 0 => log::info!("{n} abgelaufene Sitzung(en) geloescht"),
        Ok(_) => {}
        Err(e) => log::error!("{e}"),
    }
    match bingo::aufraeumen(z) {
        Ok(n) if n > 0 => log::info!("{n} inaktive Bingo-Spielsitzung(en) geloescht"),
        Ok(_) => {}
        Err(e) => log::error!("{e}"),
    }
    let n = dateien::aufraeumen(&z.konfig.exporte());
    if n > 0 {
        log::info!("{n} alte(r) Export(e) geloescht");
    }
}

async fn beenden_signal() {
    let strg_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = strg_c => {}, _ = term => {} }
    log::info!("Server wird beendet");
}

/// `tz-web health`: 0 = gesund, 1 = nicht erreichbar oder Fehler.
fn healthcheck() -> i32 {
    let adresse = SocketAddr::from(([127, 0, 0, 1], Konfig::port()));
    let ergebnis = (|| -> std::io::Result<bool> {
        let mut s = TcpStream::connect_timeout(&adresse, HEALTH_TIMEOUT)?;
        s.set_read_timeout(Some(HEALTH_TIMEOUT))?;
        s.write_all(b"GET /api/health HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
        let mut antwort = String::new();
        s.read_to_string(&mut antwort)?;
        Ok(antwort.starts_with("HTTP/1.0 200") || antwort.starts_with("HTTP/1.1 200"))
    })();
    match ergebnis {
        Ok(true) => 0,
        Ok(false) => {
            eprintln!("Healthcheck: Antwort nicht 200");
            1
        }
        Err(e) => {
            eprintln!("Healthcheck: {e}");
            1
        }
    }
}

async fn starten() -> Result<(), String> {
    let konfig = Konfig::aus_umgebung()?;
    log::info!("{} Version: {}", konfig.app_name, konfig::version_text());
    std::fs::create_dir_all(konfig.exporte())
        .map_err(|e| format!("Datenordner {} nicht beschreibbar: {e}", konfig.daten.display()))?;
    if !konfig.vorlagen.is_dir() {
        log::warn!("Vorlagenordner {} fehlt (VORLAGEN_DIR einbinden)", konfig.vorlagen.display());
    }
    match &konfig.app_url {
        Some(u) => log::info!("Oeffentliche Adresse (Links, QR-Codes): {u}"),
        None => log::info!("APP_URL nicht gesetzt: Links nutzen die aufgerufene Adresse"),
    }
    if !konfig.cookie_secure {
        log::warn!("COOKIE_SECURE=false: Sitzungs-Cookie auch ohne HTTPS (nur fuer Tests im LAN)");
    }
    let db = Db::oeffnen(&konfig.datenbank())?;
    let port = konfig.port;
    let z: Geteilt = Arc::new(Zustand::new(konfig, db));

    // Schriften im Hintergrund vorladen; danach regelmaessig aufraeumen
    let vorladen = z.clone();
    tokio::task::spawn_blocking(move || vorladen.fonts());
    let pflege = z.clone();
    tokio::spawn(async move {
        let mut takt = tokio::time::interval(AUFRAEUMEN_ALLE);
        loop {
            takt.tick().await;
            let z = pflege.clone();
            let _ = tokio::task::spawn_blocking(move || aufraeumen(&z)).await;
        }
    });

    let adresse = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(adresse).await.map_err(|e| format!("Port {port}: {e}"))?;
    log::info!("Bereit auf Port {port}");
    axum::serve(listener, router(z).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(beenden_signal())
        .await
        .map_err(|e| e.to_string())
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("health") => std::process::exit(healthcheck()),
        Some("selbsttest") => std::process::exit(selbsttest::ausfuehren()),
        _ => {}
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let laufzeit = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(l) => l,
        Err(e) => {
            log::error!("Start fehlgeschlagen: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = laufzeit.block_on(starten()) {
        log::error!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const CODE: &str = "richtiger-code";

    fn testserver(dir: &std::path::Path) -> Router {
        let vorlagen = dir.join("vorlagen");
        std::fs::create_dir_all(&vorlagen).unwrap();
        std::fs::write(
            vorlagen.join("Trupp.svg"),
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10"/></svg>"#,
        )
        .unwrap();
        let konfig = Konfig {
            port: 0,
            daten: dir.join("daten"),
            vorlagen,
            schriften: dir.join("schriften"),
            statisch: dir.join("static"),
            app_name: "Test".into(),
            zugang_code: CODE.into(),
            sitzung_stunden: 1,
            cookie_secure: false,
            proxy_vertrauen: false,
            app_url: None,
        };
        std::fs::create_dir_all(konfig.exporte()).unwrap();
        let db = Db::oeffnen(&konfig.datenbank()).unwrap();
        router(Arc::new(Zustand::new(konfig, db)))
    }

    async fn anfrage(app: &Router, methode: &str, pfad: &str, cookie: Option<&str>, body: &str) -> Response {
        let mut r = Request::builder()
            .method(methode)
            .uri(pfad)
            .header(header::CONTENT_TYPE, "application/json")
            .extension(axum::extract::ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 1))));
        if let Some(c) = cookie {
            r = r.header(header::COOKIE, c);
        }
        app.clone().oneshot(r.body(Body::from(body.to_string())).unwrap()).await.unwrap()
    }

    async fn text(r: Response) -> String {
        String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    #[tokio::test]
    async fn anmeldung_schuetzt_befehle_und_vorlagen() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());

        let r = anfrage(&app, "GET", "/api/health", None, "").await;
        assert_eq!(r.status(), StatusCode::OK);
        assert!(r.headers().contains_key("content-security-policy"));

        let r = anfrage(&app, "POST", "/api/befehl/app_info", None, "{}").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "ohne Anmeldung kein Befehl");

        let r = anfrage(&app, "POST", "/api/anmelden", None, r#"{"code":"falsch"}"#).await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);

        let r = anfrage(&app, "POST", "/api/anmelden", None, &format!(r#"{{"code":"{CODE}"}}"#)).await;
        assert_eq!(r.status(), StatusCode::OK);
        let set_cookie = r.headers()[header::SET_COOKIE].to_str().unwrap().to_string();
        assert!(set_cookie.contains("HttpOnly") && set_cookie.contains("SameSite=Lax"));
        let cookie = set_cookie.split(';').next().unwrap().to_string();

        let r = anfrage(&app, "POST", "/api/befehl/app_info", Some(&cookie), "{}").await;
        assert_eq!(r.status(), StatusCode::OK);
        assert!(text(r).await.contains(r#""plattform":"web""#));

        let r =
            anfrage(&app, "POST", "/api/befehl/katalog_laden", Some(&cookie), r#"{"ordner":"/etc"}"#).await;
        let katalog = text(r).await;
        assert!(katalog.contains("Trupp.svg"), "Katalog kommt immer aus VORLAGEN_DIR: {katalog}");

        let r = anfrage(
            &app,
            "POST",
            "/api/befehl/miniatur",
            Some(&cookie),
            r#"{"pfad":"/etc/passwd","maxPx":64}"#,
        )
        .await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST, "Pfade ausserhalb der Vorlagen sind gesperrt");

        let r = anfrage(&app, "GET", "/api/download?pfad=/etc/passwd", Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);

        let r = anfrage(&app, "POST", "/api/abmelden", Some(&cookie), "{}").await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = anfrage(&app, "POST", "/api/befehl/app_info", Some(&cookie), "{}").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Abmelden wirkt sofort");
    }

    #[tokio::test]
    async fn spiel_export_ist_herunterladbar() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let r = anfrage(&app, "POST", "/api/anmelden", None, &format!(r#"{{"code":"{CODE}"}}"#)).await;
        let cookie = r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        let pfad = dir.path().join("vorlagen/Trupp.svg");
        let auftrag = serde_json::json!({ "auftrag": {
            "art": "memory",
            "zeichen": [{ "vorlage": { "art": "datei", "pfad": pfad } }],
            "ziel_ordner": "/irgendwo"
        }});
        let r =
            anfrage(&app, "POST", "/api/befehl/spiel_exportieren", Some(&cookie), &auftrag.to_string()).await;
        assert_eq!(r.status(), StatusCode::OK);
        let bericht: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
        let ordner = bericht["ordner"].as_str().unwrap().to_string();
        assert!(
            ordner.starts_with(dir.path().join("daten/exporte").to_str().unwrap()),
            "Ziel bestimmt der Server"
        );
        let r = anfrage(&app, "GET", &format!("/api/download?pfad={ordner}"), Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers()[header::CONTENT_TYPE], "application/zip");
    }

    /// Anfrage mit zusaetzlichem Header (Bingo-Tokens).
    async fn mit_header(
        app: &Router,
        methode: &str,
        pfad: &str,
        kopf: (&str, &str),
        cookie: Option<&str>,
        body: &str,
    ) -> Response {
        let mut r = Request::builder()
            .method(methode)
            .uri(pfad)
            .header(header::CONTENT_TYPE, "application/json")
            .header(kopf.0, kopf.1)
            .extension(axum::extract::ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 1))));
        if let Some(c) = cookie {
            r = r.header(header::COOKIE, c);
        }
        app.clone().oneshot(r.body(Body::from(body.to_string())).unwrap()).await.unwrap()
    }

    async fn json(r: Response) -> serde_json::Value {
        serde_json::from_str(&text(r).await).unwrap()
    }

    #[tokio::test]
    async fn online_bingo_ablauf() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let vorlagen = dir.path().join("vorlagen");
        let zeichen: Vec<serde_json::Value> = (0..9)
            .map(|i| {
                let pfad = vorlagen.join(format!("Z{i}.svg"));
                std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><circle cx="5" cy="5" r="4"/></svg>"#).unwrap();
                serde_json::json!({ "vorlage": { "art": "datei", "pfad": pfad }, "name": format!("Zeichen {i}") })
            })
            .collect();
        let neu = serde_json::json!({ "zeichen": zeichen, "modus": "verteilt" }).to_string();

        let r = anfrage(&app, "POST", "/api/bingo/sitzung", None, &neu).await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Anlegen nur mit Zugangscode");
        let r = anfrage(&app, "POST", "/api/anmelden", None, &format!(r#"{{"code":"{CODE}"}}"#)).await;
        let sitzung =
            r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        let r = anfrage(&app, "POST", "/api/bingo/sitzung", Some(&sitzung), &neu).await;
        assert_eq!(r.status(), StatusCode::OK);
        let leitung = json(r).await["leitung"].as_str().unwrap().to_string();
        let l = ("x-bingo-leitung", leitung.as_str());

        let ansicht = json(mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await).await;
        let teilnahme = ansicht["teilnahme"].as_str().unwrap().to_string();
        let t = ("x-bingo-teilnahme", teilnahme.as_str());

        // Beitreten: falsches Token scheitert, richtiges setzt das Geraete-Cookie
        let r = mit_header(
            &app,
            "POST",
            "/api/bingo/beitreten",
            ("x-bingo-teilnahme", "falsch"),
            None,
            r#"{"name":"Anna"}"#,
        )
        .await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
        let r = mit_header(&app, "POST", "/api/bingo/beitreten", t, None, r#"{"name":" Anna "}"#).await;
        assert_eq!(r.status(), StatusCode::OK);
        let anna = r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        assert_eq!(json(r).await["status"], "wartend");
        // Gleicher Name auf einem anderen Geraet: wartet auf die Leitung
        let r = mit_header(&app, "POST", "/api/bingo/beitreten", t, None, r#"{"name":"anna"}"#).await;
        let zweites =
            r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        assert_eq!(json(r).await["status"], "uebernahme");
        let r = mit_header(&app, "GET", "/api/bingo/spieler/bilder", t, Some(&zweites), "").await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN, "ohne Zustimmung keine Karte");

        // Leitung kann nicht mit dem Teilnahme-Token handeln
        let r = mit_header(
            &app,
            "POST",
            "/api/bingo/leitung/aktion",
            ("x-bingo-leitung", teilnahme.as_str()),
            None,
            r#"{"aktion":"ziehen"}"#,
        )
        .await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);

        let start = r#"{"aktion":"starten","groesse":3,"joker":true,"zeichen":[0,1,2,3,4,5,6,7,8]}"#;
        let r = mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, start).await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, start).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "laufende Runde zuerst beenden");

        let sp = json(mit_header(&app, "GET", "/api/bingo/spieler", t, Some(&anna), "").await).await;
        assert_eq!(sp["ich"]["status"], "aktiv");
        assert_eq!(sp["runde"]["felder"].as_array().unwrap().len(), 9);
        assert!(sp["runde"]["felder"][4].is_null(), "Joker in der Mitte");
        let bilder =
            json(mit_header(&app, "GET", "/api/bingo/spieler/bilder", t, Some(&anna), "").await).await;
        assert_eq!(bilder.as_array().unwrap().len(), 9);
        assert!(bilder[0]["name"].is_null(), "Teilnehmer bekommen keine Namen zu den Bildern");

        let r =
            mit_header(&app, "POST", "/api/bingo/spieler/markieren", t, Some(&anna), r#"{"feld":0}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "nicht mehr Markierungen als Ziehungen");
        let r = mit_header(&app, "POST", "/api/bingo/spieler/bingo", t, Some(&anna), "").await;
        assert_eq!(json(r).await["gueltig"], false, "nichts gezogen = kein Bingo");

        for _ in 0..9 {
            let r = mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, r#"{"aktion":"ziehen"}"#)
                .await;
            assert_eq!(r.status(), StatusCode::OK);
        }
        let r =
            mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, r#"{"aktion":"ziehen"}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "alle gezogen");
        let r = mit_header(&app, "POST", "/api/bingo/spieler/bingo", t, Some(&anna), "").await;
        assert_eq!(json(r).await["gueltig"], false, "alles gezogen, aber nichts markiert");
        let r =
            mit_header(&app, "POST", "/api/bingo/spieler/markieren", t, Some(&anna), r#"{"feld":4}"#).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST, "Joker lässt sich nicht markieren");
        for feld in [0, 1, 2] {
            let body = format!(r#"{{"feld":{feld}}}"#);
            let r = mit_header(&app, "POST", "/api/bingo/spieler/markieren", t, Some(&anna), &body).await;
            assert_eq!(r.status(), StatusCode::OK);
        }
        let r = mit_header(&app, "POST", "/api/bingo/spieler/bingo", t, Some(&anna), "").await;
        assert_eq!(json(r).await["gueltig"], true, "erste Reihe markiert und gezogen");

        let sp = json(mit_header(&app, "GET", "/api/bingo/spieler", t, Some(&anna), "").await).await;
        assert_eq!(sp["runde"]["gezogen"].as_array().unwrap().len(), 9, "verteilt: Ziehungen mit Namen");
        let le = json(mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await).await;
        assert_eq!(le["meldungen"].as_array().unwrap().len(), 3);
        assert_eq!(le["teilnehmer"][0]["treffer"], 8, "Joker zählt nicht");
        assert_eq!(le["teilnehmer"][0]["falsch"], 0);
        assert_eq!(le["teilnehmer"][0]["richtig"], 3);
        assert_eq!(le["teilnehmer"][0]["bingo_markiert"], true);
        assert!(le["app_url"].is_null());
        assert_eq!(le["teilnehmer"][0]["gewonnen"], true);
        assert_eq!(le["teilnehmer"][0]["uebernahme"], true);

        // Zweite Runde unter demselben Link
        let r =
            mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, r#"{"aktion":"runde_beenden"}"#)
                .await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, start).await;
        assert_eq!(r.status(), StatusCode::OK);
        let le = json(mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await).await;
        assert_eq!(le["runde"]["nr"], 2);
        assert_eq!(le["meldungen"].as_array().unwrap().len(), 0);

        let qr = mit_header(
            &app,
            "POST",
            "/api/bingo/leitung/qr",
            l,
            None,
            r#"{"text":"https://example.org/bingo"}"#,
        )
        .await;
        assert!(json(qr).await["svg"].as_str().unwrap().contains("<svg"));

        let r =
            mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, r#"{"aktion":"sitzung_beenden"}"#)
                .await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = mit_header(&app, "GET", "/api/bingo/spieler", t, Some(&anna), "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "beendet = geloescht");
    }
}
