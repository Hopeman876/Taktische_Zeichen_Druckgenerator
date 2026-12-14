//! Spiele-Server des Taktische Zeichen Druckgenerators: Memory, Quiz und Bingo als Druck-PDF
//! und Online-Bingo mit einem gemeinsamen Teilnahme-Link. Eigenstaendig mit eigenem
//! Vorlagenordner, eigenen Schriften und eigenem Zugangscode (Betrieb im Container).
//!
//! ```text
//! tz-spiele             Server starten (Einstellungen ueber Umgebungsvariablen)
//! tz-spiele health      Healthcheck fuer Docker (Exit-Code 0/1)
//! tz-spiele selbsttest  Funktionsprobe beim Docker-Build (SQLite, Schriften, PDF, Zeitzone)
//! ```

mod bingo;
mod db_bingo;
mod sets;
mod zustand;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;
use tz_server::db::SITZUNG_SCHEMA;
use tz_server::server::{self, Programm};

use crate::zustand::{Geteilt, Zustand};

/// Online-Bingo: Spielsitzung mit Zeichen-Pool, Teilnehmern und Runden.
const BINGO_SCHEMA: &str = "CREATE TABLE bingo_sitzung (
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
const SPIELART_SCHEMA: &str = "ALTER TABLE bingo_sitzung ADD COLUMN spielart TEXT NOT NULL DEFAULT 'bingo'";

/// Schema der Datenbank (nur anhaengen, nie aendern).
pub const MIGRATIONEN: &[&str] = &[SITZUNG_SCHEMA, BINGO_SCHEMA, sets::SCHEMA, SPIELART_SCHEMA];

/// Startseite der Oberflaeche im `STATIC_DIR`.
const STARTSEITE: &str = "spiele.html";

/// Befehle der Oberflaeche, die der Spiele-Server anbietet (Spiele-Dialog, Einstellungen).
const BEFEHLE: &[&str] = &[
    "app_info",
    "einstellungen_laden",
    "einstellungen_speichern",
    "config_pruefen",
    "katalog_laden",
    "ordner_existiert",
    "cache_leeren",
    "schriften",
    "schriften_pruefen",
    "schriften_bericht",
    "miniatur",
    "spiel_raster",
    "spiel_vorschau",
    "spiel_exportieren",
    "export_abbrechen",
];

fn router(z: Geteilt) -> Router {
    let geschuetzt = Router::new()
        .route("/api/bingo/sitzung", post(bingo::anlegen))
        .route("/api/spiele/sets", get(sets::alle).post(sets::neu))
        .route("/api/spiele/sets/{id}", get(sets::laden).delete(sets::loeschen))
        .route("/api/spiele/sets/{id}/name", post(sets::umbenennen))
        .with_state(z.clone());
    // Online-Bingo: Leitung per Token im Header, Teilnehmer per Link-Token und Geraete-Cookie
    let oeffentlich = Router::new()
        .route("/api/bingo/leitung", get(bingo::leitung_lesen))
        .route("/api/bingo/leitung/zeichen", get(bingo::leitung_zeichen))
        .route("/api/bingo/leitung/aktion", post(bingo::leitung_aktion))
        .route("/api/bingo/leitung/qr", post(bingo::leitung_qr))
        .route("/api/bingo/beitreten", post(bingo::beitreten))
        .route("/api/bingo/spieler", get(bingo::spieler_lesen))
        .route("/api/bingo/spieler/bilder", get(bingo::spieler_bilder))
        .route("/api/bingo/spieler/markieren", post(bingo::markieren))
        .route("/api/bingo/spieler/bingo", post(bingo::bingo_melden))
        .with_state(z.clone());
    server::router(z.basis.clone(), Some(BEFEHLE), geschuetzt, oeffentlich, STARTSEITE)
}

fn zustand(basis: tz_server::Geteilt) -> Geteilt {
    Arc::new(Zustand { basis, bingo: bingo::Staende::default() })
}

fn aufraeumen(z: &Zustand) {
    match bingo::aufraeumen(z) {
        Ok(n) if n > 0 => log::info!("{n} inaktive Bingo-Spielsitzung(en) geloescht"),
        Ok(_) => {}
        Err(e) => log::error!("{e}"),
    }
}

fn main() {
    std::process::exit(server::hauptprogramm(Programm {
        name: "Spiele-Server",
        app_name: "Taktische Zeichen Spiele",
        datenbank: "tzdg-spiele.db",
        migrationen: MIGRATIONEN,
        zustand,
        router,
        aufraeumen,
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
        let vorlagen = dir.join("vorlagen");
        std::fs::create_dir_all(&vorlagen).unwrap();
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
        let db = Db::oeffnen(&konfig.datenbank("test.db"), MIGRATIONEN).unwrap();
        router(zustand(Arc::new(Basis::new(konfig, db))))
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

    async fn anmelden(app: &Router) -> String {
        let r = anfrage(app, "POST", "/api/anmelden", None, &format!(r#"{{"code":"{CODE}"}}"#)).await;
        r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string()
    }

    #[tokio::test]
    async fn nur_spiele_befehle_und_sets() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        std::fs::create_dir_all(dir.path().join("vorlagen/THW")).unwrap();
        let pfad = dir.path().join("vorlagen/THW/GKW.svg");
        std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#).unwrap();
        let cookie = anmelden(&app).await;

        let r = anfrage(&app, "POST", "/api/befehl/app_info", Some(&cookie), "{}").await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = anfrage(&app, "POST", "/api/befehl/exportieren", Some(&cookie), "{}").await;
        assert_eq!(
            r.status(),
            StatusCode::BAD_REQUEST,
            "Druck-Export des Druckgenerators gibt es hier nicht"
        );

        let r = anfrage(&app, "GET", "/api/spiele/sets", None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Sets nur mit Anmeldung");
        let neu = serde_json::json!({ "name": "Fahrzeuge", "zeichen": [
            { "vorlage": { "art": "datei", "pfad": pfad }, "name": "Gerätekraftwagen" }
        ]});
        let r = anfrage(&app, "POST", "/api/spiele/sets", Some(&cookie), &neu.to_string()).await;
        assert_eq!(r.status(), StatusCode::OK);
        let id = serde_json::from_str::<serde_json::Value>(&text(r).await).unwrap()["id"].as_i64().unwrap();
        std::fs::remove_file(&pfad).unwrap();
        let r = anfrage(&app, "GET", &format!("/api/spiele/sets/{id}"), Some(&cookie), "").await;
        let inhalt: serde_json::Value = serde_json::from_str(&text(r).await).unwrap();
        assert_eq!(inhalt["fehlend"][0], "THW/GKW.svg", "fehlende Vorlage wird gemeldet");
        assert_eq!(inhalt["zeichen"].as_array().unwrap().len(), 0);
        let r = anfrage(&app, "DELETE", &format!("/api/spiele/sets/{id}"), Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::OK);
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
