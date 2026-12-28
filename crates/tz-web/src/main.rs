//! Web-Server des Taktische Zeichen Druckgenerators: dieselbe Oberflaeche wie die Desktop-App,
//! im Browser, fuer den Betrieb in einem Container (Docker, Dockhand auf der Synology).
//! Online-Bingo, Online-Schiffe-versenken und Online-Memory lassen sich mit `ONLINE_BINGO=false`,
//! `ONLINE_SCHIFFE=false` bzw. `ONLINE_MEMORY=false` abschalten (z. B. wenn dafuer der eigenstaendige Spiele-Server
//! `tz-spiele` laeuft).
//!
//! ```text
//! tz-web             Server starten (Einstellungen ueber Umgebungsvariablen, siehe tz-server)
//! tz-web health      Healthcheck fuer Docker: fragt /api/health auf 127.0.0.1 ab (Exit-Code 0/1)
//! tz-web selbsttest  Funktionsprobe beim Docker-Build (SQLite, Schriften, PDF, Zeitzone)
//! ```

use std::sync::Arc;

use axum::Router;
use tz_server::db::SITZUNG_SCHEMA;
use tz_server::server::{self, Programm};
use tz_server::Geteilt;
use tz_server::{bingo, memory, paarbilder, schiffe, sets};

/// Schema 2 enthielt bis Dezember 2026 Online-Bingo (jetzt im Spiele-Server): leerer Schritt,
/// damit bestehende Datenbanken ihren Stand behalten.
const FRUEHER_BINGO: &str = "SELECT 1";
/// Tabellen des frueheren Online-Bingos entfernen.
const BINGO_ENTFERNEN: &str = "DROP TABLE IF EXISTS bingo_meldung;
    DROP TABLE IF EXISTS bingo_karte;
    DROP TABLE IF EXISTS bingo_runde;
    DROP TABLE IF EXISTS bingo_teilnehmer;
    DROP TABLE IF EXISTS bingo_zeichen;
    DROP TABLE IF EXISTS bingo_sitzung";

/// Schema der Datenbank (nur anhaengen, nie aendern). Online-Bingo kam nach der Trennung als
/// Schalter zurueck: Schritt 4 und 5 legen die Tabellen wie im Spiele-Server wieder an.
const MIGRATIONEN: &[&str] = &[
    SITZUNG_SCHEMA,
    FRUEHER_BINGO,
    BINGO_ENTFERNEN,
    bingo::SCHEMA,
    bingo::SPIELART_SCHEMA,
    bingo::BEZEICHNUNG_SCHEMA,
    bingo::LEITUNG_SCHEMA,
    schiffe::SCHEMA,
    schiffe::SCHUETZE_SCHEMA,
    memory::SCHEMA,
    sets::SCHEMA,
];

fn router(z: Arc<tz_server::Basis>) -> Router {
    let mut geschuetzt = sets::routen(z.clone());
    let mut oeffentlich = Router::new();
    if z.konfig.online_bingo {
        let (g, o) = bingo::routen(z.clone());
        geschuetzt = geschuetzt.merge(g);
        oeffentlich = oeffentlich.merge(o);
    }
    if z.konfig.online_schiffe {
        let (g, o) = schiffe::routen(z.clone());
        geschuetzt = geschuetzt.merge(g);
        oeffentlich = oeffentlich.merge(o);
    }
    if z.konfig.online_memory {
        let (g, o) = memory::routen(z.clone());
        geschuetzt = geschuetzt.merge(g).merge(paarbilder::routen(z.clone()));
        oeffentlich = oeffentlich.merge(o);
    }
    // Gemeinsame Sitzungs-Uebersicht, sobald eines der Online-Spiele angeboten wird
    if z.konfig.online_bingo || z.konfig.online_schiffe || z.konfig.online_memory {
        geschuetzt = geschuetzt.merge(bingo::sitzungen_routen(z.clone()));
    }
    server::router(z, None, geschuetzt, oeffentlich, "index.html")
}

fn zustand(basis: Geteilt) -> Geteilt {
    basis
}

fn main() {
    std::process::exit(server::hauptprogramm(Programm {
        name: "Druckgenerator",
        app_name: "Taktische Zeichen Druckgenerator",
        datenbank: "tzdg-web.db",
        migrationen: MIGRATIONEN,
        zustand,
        router,
        aufraeumen: bingo::aufraeumen_melden,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::Request;
    use axum::http::{header, StatusCode};
    use axum::response::Response;
    use http_body_util::BodyExt;
    use std::net::SocketAddr;
    use tower::ServiceExt;
    use tz_server::db::Db;
    use tz_server::konfig::Konfig;
    use tz_server::Basis;

    const CODE: &str = "richtiger-code";

    fn testserver(dir: &std::path::Path) -> Router {
        testserver_mit(dir, true)
    }

    fn testserver_mit(dir: &std::path::Path, online_bingo: bool) -> Router {
        testserver_spiele(dir, online_bingo, online_bingo)
    }

    fn testserver_spiele(dir: &std::path::Path, online_bingo: bool, online_schiffe: bool) -> Router {
        testserver_alle(dir, online_bingo, online_schiffe, false)
    }

    fn testserver_alle(
        dir: &std::path::Path,
        online_bingo: bool,
        online_schiffe: bool,
        online_memory: bool,
    ) -> Router {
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
            online_bingo,
            online_schiffe,
            online_memory,
            sicherung_stunden: 0,
        };
        std::fs::create_dir_all(konfig.exporte()).unwrap();
        let db = Db::oeffnen(&konfig.datenbank("test.db"), MIGRATIONEN).unwrap();
        router(Arc::new(Basis::new(konfig, db)))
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

    #[test]
    fn datenbank_vor_der_trennung_wird_neu_aufgebaut() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("alt.db");
        // Stand vor der Trennung: Schema 2 mit einer (alten) Bingo-Tabelle
        Db::oeffnen(&pfad, &[SITZUNG_SCHEMA, "CREATE TABLE bingo_sitzung (id TEXT)"]).unwrap();
        let db = Db::oeffnen(&pfad, MIGRATIONEN).unwrap();
        let spalten: i64 = db
            .mit(|c| c.query_row("SELECT count(*) FROM pragma_table_info('bingo_sitzung')", [], |r| r.get(0)))
            .unwrap();
        assert!(spalten > 1, "alte Tabelle entfernt, aktuelle angelegt");
    }

    #[tokio::test]
    async fn online_bingo_per_schalter() {
        let dir = tempfile::tempdir().unwrap();
        let an = testserver_mit(&dir.path().join("an"), true);
        let r = anfrage(&an, "GET", "/api/bingo/leitung", None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
        assert!(text(r).await.contains("Spielsitzung"), "Bingo-Route vorhanden, nur ohne gueltiges Token");

        let aus = testserver_mit(&dir.path().join("aus"), false);
        let r = anfrage(&aus, "GET", "/api/bingo/leitung", None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
        assert!(text(r).await.contains("Unbekannte Adresse"), "ONLINE_BINGO=false: keine Bingo-Routen");
        let r = anfrage(&aus, "GET", "/api/bingo/sitzungen", None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "ohne Online-Spiele keine Sitzungs-Uebersicht");
    }

    #[tokio::test]
    async fn sets_und_projekte_anderer_rechner() {
        let dir = tempfile::tempdir().unwrap();
        // Sets gibt es auch ohne Online-Spiele, die Druckspiele nutzen sie
        let app = testserver_alle(dir.path(), false, false, false);
        let r = anfrage(&app, "GET", "/api/spiele/sets", None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        let r = anfrage(&app, "POST", "/api/anmelden", None, &format!(r#"{{"code":"{CODE}"}}"#)).await;
        let cookie = r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string();
        let pfad = dir.path().join("vorlagen/THW/GKW.svg");
        std::fs::create_dir_all(pfad.parent().unwrap()).unwrap();
        std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#).unwrap();

        let gesucht = r#"{"gesucht":[{"pfad":"C:\\V\\THW\\GKW.svg","kategorie":"THW","name":"GKW"},
            {"pfad":"C:\\V\\Fehlt.svg","name":"Fehlt"}]}"#;
        let r = anfrage(&app, "POST", "/api/befehl/vorlagen_finden", Some(&cookie), gesucht).await;
        let gefunden: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
        assert_eq!(gefunden, serde_json::json!([pfad, null]));

        let neu = serde_json::json!({ "name": "THW", "zeichen": [{ "vorlage": { "art": "datei", "pfad": pfad } }] });
        let r = anfrage(&app, "POST", "/api/spiele/sets", Some(&cookie), &neu.to_string()).await;
        assert_eq!(r.status(), StatusCode::OK);

        // Eine fehlende Vorlage betrifft nur ihren Posten
        let zeichen = |pfad: &std::path::Path| {
            serde_json::json!({ "vorlage": { "art": "datei", "pfad": pfad }, "modus": "ohne_text", "text": null,
                "grafik_position": "mittig", "grafik_max_mm": null })
        };
        let a = serde_json::json!({ "zeichen": [zeichen(std::path::Path::new("C:\\x.svg")), zeichen(&pfad)],
            "config": tz_core::config::DruckConfig::default() });
        let r = anfrage(&app, "POST", "/api/befehl/auftrag_pruefen", Some(&cookie), &a.to_string()).await;
        let p: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
        assert!(p[0]["fehler"].is_string());
        assert!(p[1]["fehler"].is_null());
    }

    #[tokio::test]
    async fn online_schiffe_per_schalter() {
        let dir = tempfile::tempdir().unwrap();
        // Nur Schiffe versenken: eigene Routen und die gemeinsame Uebersicht, kein Bingo
        let nur = testserver_spiele(&dir.path().join("nur"), false, true);
        let r = anfrage(&nur, "GET", "/api/schiffe/leitung", None, "").await;
        assert!(text(r).await.contains("Spielsitzung"), "Schiffe-Route vorhanden, nur ohne gueltiges Token");
        let r = anfrage(&nur, "GET", "/api/bingo/leitung", None, "").await;
        assert!(text(r).await.contains("Unbekannte Adresse"));
        let r = anfrage(&nur, "GET", "/api/bingo/sitzungen", None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Uebersicht vorhanden, braucht die Anmeldung");

        let ohne = testserver_spiele(&dir.path().join("ohne"), true, false);
        let r = anfrage(&ohne, "GET", "/api/schiffe/leitung", None, "").await;
        assert!(text(r).await.contains("Unbekannte Adresse"), "ONLINE_SCHIFFE=false: keine Schiffe-Routen");
    }

    #[tokio::test]
    async fn online_memory_per_schalter() {
        let dir = tempfile::tempdir().unwrap();
        let nur = testserver_alle(&dir.path().join("nur"), false, false, true);
        let r = anfrage(&nur, "GET", "/api/memory/leitung", None, "").await;
        assert!(text(r).await.contains("Spielsitzung"), "Memory-Route vorhanden, nur ohne gueltiges Token");
        for pfad in ["/api/memory/bilder", "/api/bingo/sitzungen"] {
            let r = anfrage(&nur, "GET", pfad, None, "").await;
            assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "{pfad} braucht die Anmeldung");
        }
        let ohne = testserver_spiele(&dir.path().join("ohne"), true, true);
        for pfad in ["/api/memory/leitung", "/api/memory/bilder"] {
            let r = anfrage(&ohne, "GET", pfad, None, "").await;
            assert!(text(r).await.contains("Unbekannte Adresse"), "ONLINE_MEMORY=false: {pfad} fehlt");
        }
    }

    #[test]
    fn bingo_tabellen_nach_frueherem_entfernen_wieder_da() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("alt.db");
        // Stand nach der Trennung: Schema 3 ohne Bingo-Tabellen
        Db::oeffnen(&pfad, &MIGRATIONEN[..3]).unwrap();
        let db = Db::oeffnen(&pfad, MIGRATIONEN).unwrap();
        let anzahl: i64 = db
            .mit(|c| {
                c.query_row("SELECT count(*) FROM sqlite_master WHERE name = 'bingo_sitzung'", [], |r| {
                    r.get(0)
                })
            })
            .unwrap();
        assert_eq!(anzahl, 1);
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

        // Beispielzeichen der Tour liegen im Datenordner und duerfen gerendert werden
        let r = anfrage(&app, "POST", "/api/befehl/beispiel_zeichen", Some(&cookie), "{}").await;
        assert_eq!(r.status(), StatusCode::OK);
        let beispiele: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
        let pfad = beispiele[0]["vorlage"]["pfad"].as_str().unwrap().to_string();
        let r = anfrage(
            &app,
            "POST",
            "/api/befehl/miniatur",
            Some(&cookie),
            &serde_json::json!({ "pfad": pfad, "maxPx": 64 }).to_string(),
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK, "Miniatur eines Beispielzeichens");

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
}
