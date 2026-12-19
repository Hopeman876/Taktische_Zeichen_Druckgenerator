//! Gemeinsamer Rahmen beider Server: Router mit Anmeldung, Sicherheits-Headern, Healthcheck,
//! Fortschritt und statischer Oberflaeche; Start mit Wiederherstellung, Aufraeumen und
//! Datensicherung; Unterbefehle `health`, `selbsttest` und `sicherung`.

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
use axum::routing::{any, get, post};
use axum::{Json, Router};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::{Stream, StreamExt};
use tower_http::services::{ServeDir, ServeFile};

use crate::basis::{Basis, Geteilt};
use crate::db::Db;
use crate::konfig::{self, Konfig};
use crate::sicherung::{self, Ergebnis};
use crate::{befehle, dateien, selbsttest, zugang};

/// Groesste Anfrage (Auftraege mit vielen Zeichen) in Bytes.
const MAX_ANFRAGE_BYTES: usize = 16 * 1024 * 1024;
/// Abstand der Aufraeum-Laeufe (Sitzungen, Exporte und was der Server ergaenzt).
const AUFRAEUMEN_ALLE: Duration = Duration::from_secs(3600);
/// Sekunden je Stunde (Abstand der Sicherungen kommt in Stunden).
const SEKUNDEN_JE_STUNDE: u64 = 3600;
/// Zeitlimit der Healthcheck-Abfrage.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(4);
/// Hoechstzahl der Hintergrund-Threads (Tokio-Standard: 512). Muss deutlich unter `pids_limit`
/// des Containers bleiben (Compose-Vorgabe 256), sonst scheitert das Anlegen neuer Threads.
const MAX_HINTERGRUND_THREADS: usize = 64;
/// Log-Filter ohne eigene Angabe in `RUST_LOG`. `simplecss` meldet jede `@font-face`-Regel der
/// Vorlagen als Warnung und fuellt sonst das Log.
const LOG_FILTER: &str = "info,simplecss=error";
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

/// Unbekannte Adresse unter `/api/`: 404 statt der Startseite der Oberflaeche.
async fn api_unbekannt() -> Response {
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "fehler": "Unbekannte Adresse" }))).into_response()
}

/// Welche Befehle unter `/api/befehl/{name}` erlaubt sind (`None` = alle).
pub type Befehlsliste = Option<&'static [&'static str]>;

/// Baut den vollstaendigen Router.
///
/// - `befehle`: erlaubte Befehle der Oberflaeche (mit Anmeldung)
/// - `geschuetzt`: weitere Routen, die eine Anmeldung brauchen
/// - `oeffentlich`: weitere Routen ohne Anmeldung (z. B. Online-Bingo fuer Teilnehmer)
/// - `index`: Startseite der Oberflaeche im `STATIC_DIR` (auch fuer unbekannte Pfade)
pub fn router(
    z: Geteilt,
    befehle: Befehlsliste,
    geschuetzt: Router,
    oeffentlich: Router,
    index: &str,
) -> Router {
    let befehl = move |s: State<Geteilt>, n: axum::extract::Path<String>, a: Json<serde_json::Value>| async move {
        befehle::handler(s, n, a, befehle).await
    };
    let gemeinsam_geschuetzt = Router::new()
        .route("/api/befehl/{name}", post(befehl))
        .route("/api/fortschritt", get(fortschritt))
        .route("/api/download", get(dateien::download))
        .with_state(z.clone());
    let pflicht = middleware::from_fn_with_state(z.clone(), zugang::pflicht);
    let statisch = ServeDir::new(&z.konfig.statisch)
        .append_index_html_on_directories(false)
        .fallback(ServeFile::new(z.konfig.statisch.join(index)));
    let start = ServeFile::new(z.konfig.statisch.join(index));
    Router::new()
        .route("/api/health", get(health))
        .route("/api/sitzung", get(zugang::sitzung))
        .route("/api/anmelden", post(zugang::anmelden))
        .route("/api/abmelden", post(zugang::abmelden))
        .with_state(z)
        .merge(gemeinsam_geschuetzt.merge(geschuetzt).route_layer(pflicht))
        .merge(oeffentlich)
        .route("/api/{*rest}", any(api_unbekannt))
        .route_service("/", start)
        .fallback_service(statisch)
        .layer(DefaultBodyLimit::max(MAX_ANFRAGE_BYTES))
        .layer(middleware::from_fn(sicherheits_header))
}

/// Was ein Server beim Start beitraegt.
pub struct Programm<Z> {
    /// Name fuer Log-Zeilen, z. B. "Druckgenerator".
    pub name: &'static str,
    /// Anzeigename in der Oberflaeche, wenn `APP_NAME` fehlt.
    pub app_name: &'static str,
    /// Datenbankdatei im Datenordner.
    pub datenbank: &'static str,
    /// Migrationen (erster Eintrag: `db::SITZUNG_SCHEMA`).
    pub migrationen: &'static [&'static str],
    /// Eigener Zustand aus der gemeinsamen Basis.
    pub zustand: fn(Geteilt) -> Arc<Z>,
    /// Vollstaendiger Router (meist ueber [`router`]).
    pub router: fn(Arc<Z>) -> Router,
    /// Zusaetzliches Aufraeumen (stuendlich, im Hintergrund-Thread).
    pub aufraeumen: fn(&Z),
}

/// Aufraeumen beim Start und danach stuendlich.
fn aufraeumen(z: &Basis) {
    match z.db.aufraeumen(zugang::jetzt()) {
        Ok(n) if n > 0 => log::info!("{n} abgelaufene Sitzung(en) geloescht"),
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

/// `health`: 0 = gesund, 1 = nicht erreichbar oder Fehler.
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

/// `sicherung`: Sicherungskopie neben dem laufenden Server schreiben. 0 = gesichert.
fn sicherung_befehl(datei: &str) -> i32 {
    let daten = Konfig::daten_ordner();
    match sicherung::sichern_datei(&daten, datei) {
        Ok(e) => {
            let ziel = sicherung::sicherungsdatei(&daten, datei);
            match e {
                Ergebnis::Geschrieben => println!("Sicherung geschrieben: {}", ziel.display()),
                Ergebnis::Unveraendert => println!("Keine Aenderung, Sicherung aktuell: {}", ziel.display()),
            }
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// Sicherungslaeufe im Hintergrund: beim Start und danach alle `stunden` Stunden.
fn sicherung_planen(db: Db, daten: std::path::PathBuf, datei: &'static str, stunden: u64) {
    if stunden == 0 {
        log::warn!("SICHERUNG_STUNDEN=0: keine automatische Datenbank-Sicherung");
        return;
    }
    log::info!(
        "Datenbank-Sicherung alle {stunden} Stunde(n) bei Aenderungen nach {}",
        sicherung::sicherungsdatei(&daten, datei).display()
    );
    tokio::spawn(async move {
        let mut takt = tokio::time::interval(Duration::from_secs(stunden.saturating_mul(SEKUNDEN_JE_STUNDE)));
        let mut stand = None;
        loop {
            takt.tick().await;
            let (db, daten) = (db.clone(), daten.clone());
            let lauf = tokio::task::spawn_blocking(move || db.sichern(&daten, datei, stand)).await;
            match lauf {
                Ok(Ok((neu, ergebnis))) => {
                    if ergebnis == Ergebnis::Geschrieben {
                        log::info!("Datenbank-Sicherung geschrieben");
                    }
                    stand = Some(neu);
                }
                Ok(Err(e)) => log::error!("{e}"),
                Err(e) => log::error!("Sicherung: {e}"),
            }
        }
    });
}

async fn starten<Z: Send + Sync + 'static>(p: Programm<Z>) -> Result<(), String> {
    let konfig = Konfig::aus_umgebung(p.app_name)?;
    log::info!("{} ({}) Version: {}", konfig.app_name, p.name, konfig::version_text());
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
    sicherung::ordner_anlegen(&konfig.daten)?;
    sicherung::wiederherstellen(&konfig.daten, p.datenbank, p.migrationen.len())?;
    let db = Db::oeffnen(&konfig.datenbank(p.datenbank), p.migrationen)?;
    sicherung_planen(db.clone(), konfig.daten.clone(), p.datenbank, konfig.sicherung_stunden);
    let port = konfig.port;
    let basis: Geteilt = Arc::new(Basis::new(konfig, db));
    let zustand = (p.zustand)(basis.clone());

    // Schriften im Hintergrund vorladen (Anzahl ins Log: hilft beim Einrichten)
    let vorladen = basis.clone();
    tokio::task::spawn_blocking(move || {
        let n = vorladen.fonts().familien().len();
        log::info!("{n} Schriftfamilien geladen (System und {})", vorladen.konfig.schriften.display());
    });
    let pflege = zustand.clone();
    let extra = p.aufraeumen;
    tokio::spawn(async move {
        let mut takt = tokio::time::interval(AUFRAEUMEN_ALLE);
        loop {
            takt.tick().await;
            let (b, z) = (basis.clone(), pflege.clone());
            let _ = tokio::task::spawn_blocking(move || {
                aufraeumen(&b);
                extra(&z);
            })
            .await;
        }
    });

    let adresse = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(adresse).await.map_err(|e| format!("Port {port}: {e}"))?;
    log::info!("Bereit auf Port {port}");
    axum::serve(listener, (p.router)(zustand).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(beenden_signal())
        .await
        .map_err(|e| e.to_string())
}

/// Einstieg fuer `main()`: Unterbefehle `health`, `selbsttest` und `sicherung`, sonst Server starten.
/// Kehrt nur im Fehlerfall zurueck (Exit-Code).
pub fn hauptprogramm<Z: Send + Sync + 'static>(p: Programm<Z>) -> i32 {
    match std::env::args().nth(1).as_deref() {
        Some("health") => return healthcheck(),
        Some("selbsttest") => return selbsttest::ausfuehren(),
        Some("sicherung") => return sicherung_befehl(p.datenbank),
        _ => {}
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(LOG_FILTER)).init();
    panics_protokollieren();
    let laufzeit = match tokio::runtime::Builder::new_multi_thread()
        .max_blocking_threads(MAX_HINTERGRUND_THREADS)
        .enable_all()
        .build()
    {
        Ok(l) => l,
        Err(e) => {
            log::error!("Start fehlgeschlagen: {e}");
            return 1;
        }
    };
    let code = match laufzeit.block_on(starten(p)) {
        Ok(()) => 0,
        Err(e) => {
            log::error!("{e}");
            1
        }
    };
    log::info!("Server beendet (Exit-Code {code})");
    code
}

/// Schreibt jeden Panic mit Thread und Ort ins Log (zusaetzlich zur Standardausgabe von Rust),
/// damit unerwartete Abbrueche im Container-Log eindeutig zu finden sind.
fn panics_protokollieren() {
    let standard = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("unbenannt").to_string();
        log::error!("Panic im Thread {thread}: {info}");
        standard(info);
    }));
}
