//! Spiele-Server des Taktische Zeichen Druckgenerators: Memory, Schiffe versenken und Bingo als
//! Druck-PDF, dazu Online-Bingo, Online-Schiffe-versenken und Online-Memory mit einem gemeinsamen Teilnahme-Link. Eigenstaendig mit eigenem
//! Vorlagenordner, eigenen Schriften und eigenem Zugangscode (Betrieb im Container).
//!
//! ```text
//! tz-spiele             Server starten (Einstellungen ueber Umgebungsvariablen)
//! tz-spiele health      Healthcheck fuer Docker (Exit-Code 0/1)
//! tz-spiele selbsttest  Funktionsprobe beim Docker-Build (SQLite, Schriften, PDF, Zeitzone)
//! ```

mod sets;

use axum::routing::{get, post};
use axum::Router;
use tz_server::db::SITZUNG_SCHEMA;
use tz_server::server::{self, Programm};
use tz_server::Geteilt;
use tz_server::{bingo, memory, paarbilder, schiffe};

/// Schema der Datenbank (nur anhaengen, nie aendern).
pub const MIGRATIONEN: &[&str] = &[
    SITZUNG_SCHEMA,
    bingo::SCHEMA,
    sets::SCHEMA,
    bingo::SPIELART_SCHEMA,
    bingo::BEZEICHNUNG_SCHEMA,
    bingo::LEITUNG_SCHEMA,
    schiffe::SCHEMA,
    schiffe::SCHUETZE_SCHEMA,
    memory::SCHEMA,
];

/// Startseite der Oberflaeche im `STATIC_DIR`.
const STARTSEITE: &str = "spiele.html";

/// Befehle der Oberflaeche, die der Spiele-Server anbietet (Spiele-Dialog, Einstellungen).
const BEFEHLE: &[&str] = &[
    "app_info",
    "beispiel_zeichen",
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
    let (bingo_geschuetzt, bingo_oeffentlich) = bingo::routen(z.clone());
    let (schiffe_geschuetzt, schiffe_oeffentlich) = schiffe::routen(z.clone());
    let (memory_geschuetzt, memory_oeffentlich) = memory::routen(z.clone());
    let geschuetzt = Router::new()
        .route("/api/spiele/sets", get(sets::alle).post(sets::neu))
        .route("/api/spiele/sets/{id}", get(sets::laden).delete(sets::loeschen))
        .route("/api/spiele/sets/{id}/name", post(sets::umbenennen))
        .with_state(z.clone())
        .merge(bingo_geschuetzt)
        .merge(schiffe_geschuetzt)
        .merge(memory_geschuetzt)
        .merge(paarbilder::routen(z.clone()))
        .merge(bingo::sitzungen_routen(z.clone()));
    let oeffentlich = bingo_oeffentlich.merge(schiffe_oeffentlich).merge(memory_oeffentlich);
    server::router(z, Some(BEFEHLE), geschuetzt, oeffentlich, STARTSEITE)
}

fn zustand(basis: Geteilt) -> Geteilt {
    basis
}

fn aufraeumen(z: &tz_server::Basis) {
    bingo::aufraeumen_melden(z);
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
    use std::sync::Arc;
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
            online_bingo: true,
            online_schiffe: true,
            online_memory: true,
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
    #[tokio::test]
    async fn bingo_uebersicht_und_bezeichnung() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let vorlagen = dir.path().join("vorlagen");
        let pfad = vorlagen.join("Z.svg");
        std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#).unwrap();
        let zeichen = serde_json::json!([{ "vorlage": { "art": "datei", "pfad": pfad }, "name": "Z" }]);
        let cookie = anmelden(&app).await;

        let r = anfrage(&app, "GET", "/api/bingo/sitzungen", None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Übersicht nur mit Zugangscode");
        let zu_lang =
            serde_json::json!({ "zeichen": zeichen, "modus": "vor_ort", "bezeichnung": "x".repeat(61) });
        let r = anfrage(&app, "POST", "/api/bingo/sitzung", Some(&cookie), &zu_lang.to_string()).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);

        let neu = serde_json::json!({ "zeichen": zeichen, "modus": "vor_ort", "bezeichnung": " Abend " });
        let angelegt =
            json(anfrage(&app, "POST", "/api/bingo/sitzung", Some(&cookie), &neu.to_string()).await).await;
        let leitung = angelegt["leitung"].as_str().unwrap().to_string();
        let id = angelegt["id"].as_str().unwrap().to_string();
        let ohne = serde_json::json!({ "zeichen": zeichen, "modus": "verteilt" });
        let r = anfrage(&app, "POST", "/api/bingo/sitzung", Some(&cookie), &ohne.to_string()).await;
        assert_eq!(r.status(), StatusCode::OK, "Bezeichnung ist optional");

        let l = ("x-bingo-leitung", leitung.as_str());
        let le = json(mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await).await;
        assert_eq!(le["bezeichnung"], "Abend");
        assert_eq!(le["id"], id.as_str());
        let body = r#"{"aktion":"bezeichnung","bezeichnung":"Ausbildung"}"#;
        let r = mit_header(&app, "POST", "/api/bingo/leitung/aktion", l, None, body).await;
        assert_eq!(r.status(), StatusCode::OK, "Leitung ändert die Bezeichnung");

        let ue = json(anfrage(&app, "GET", "/api/bingo/sitzungen", Some(&cookie), "").await).await;
        let liste = ue["sitzungen"].as_array().unwrap();
        assert_eq!(liste.len(), 2);
        assert_eq!(ue["inaktiv_tage"], 7);
        let eintrag = liste.iter().find(|s| s["id"] == id.as_str()).unwrap();
        assert_eq!(eintrag["bezeichnung"], "Ausbildung");
        assert!(eintrag.get("leitung").is_none(), "keine Links in der Übersicht");
        assert_eq!(eintrag["oeffnen"], true);

        let link = format!("/api/bingo/sitzungen/{id}/leitung");
        let r = anfrage(&app, "GET", &link, None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Leitungslink nur mit Zugangscode");
        let r = json(anfrage(&app, "GET", &link, Some(&cookie), "").await).await;
        assert_eq!(r["leitung"], leitung.as_str(), "Übersicht öffnet die Sitzung auf jedem Gerät");
        let r = anfrage(&app, "GET", "/api/bingo/sitzungen/gibt-es-nicht/leitung", Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);

        let r = anfrage(&app, "DELETE", &format!("/api/bingo/sitzungen/{id}"), None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        let r = anfrage(&app, "DELETE", &format!("/api/bingo/sitzungen/{id}"), Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = anfrage(&app, "DELETE", &format!("/api/bingo/sitzungen/{id}"), Some(&cookie), "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
        let r = mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "Leitungslink ist danach ungültig");
        let ue = json(anfrage(&app, "GET", "/api/bingo/sitzungen", Some(&cookie), "").await).await;
        assert_eq!(ue["sitzungen"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn online_schiffe_versenken_ablauf() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let vorlagen = dir.path().join("vorlagen");
        let zeichen: Vec<serde_json::Value> = (0..8)
            .map(|i| {
                let pfad = vorlagen.join(format!("S{i}.svg"));
                std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="9" height="9"/></svg>"#).unwrap();
                serde_json::json!({ "vorlage": { "art": "datei", "pfad": pfad }, "name": format!("Zeichen {i}") })
            })
            .collect();
        let cookie = anmelden(&app).await;
        let neu = serde_json::json!({ "zeichen": zeichen, "bezeichnung": "Duell", "ziel": 1, "spalten": 2 });
        let r = anfrage(&app, "POST", "/api/schiffe/sitzung", None, &neu.to_string()).await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Anlegen nur mit Zugangscode");
        let r = anfrage(&app, "POST", "/api/schiffe/sitzung", Some(&cookie), &neu.to_string()).await;
        assert_eq!(r.status(), StatusCode::OK);
        let leitung = json(r).await["leitung"].as_str().unwrap().to_string();
        let l = ("x-bingo-leitung", leitung.as_str());

        // Bingo-Routen kennen die Sitzung nicht (jedes Spiel hat eigene Routen)
        let r = mit_header(&app, "GET", "/api/bingo/leitung", l, None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert_eq!(le["teams"][0]["name"], "Team 1");
        assert_eq!(le["einstellungen"]["zeilen"], 4);
        assert_eq!(le["anzahl_zeichen"], 8);
        let teilnahme = le["teilnahme"].as_str().unwrap().to_string();
        let t = ("x-bingo-teilnahme", teilnahme.as_str());

        // Je ein Mitglied pro Team
        let mut geraete = Vec::new();
        for (name, team) in [("Anna", 0), ("Ben", 1)] {
            let body = format!(r#"{{"name":"{name}","team":{team}}}"#);
            let r = mit_header(&app, "POST", "/api/schiffe/beitreten", t, None, &body).await;
            assert_eq!(r.status(), StatusCode::OK);
            let c = r.headers()[header::SET_COOKIE].to_str().unwrap();
            assert!(c.contains("Path=/api/schiffe"));
            geraete.push(c.split(';').next().unwrap().to_string());
        }
        let (anna, ben) = (geraete[0].as_str(), geraete[1].as_str());
        let r = mit_header(&app, "GET", "/api/schiffe/team/bilder", t, None, "").await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN, "Bilder nur fuer Teammitglieder");
        let bilder = json(mit_header(&app, "GET", "/api/schiffe/team/bilder", t, Some(anna), "").await).await;
        assert!(bilder[0]["name"].is_null(), "Teams sehen keine Namen");

        // Zu grosses Blatt fuer den Vorrat, Ziel zu hoch, dann 2 x 2 mit 1 Treffer zum Sieg
        let body = r#"{"aktion":"starten","spalten":3,"zeilen":3,"ziel":1}"#;
        let r = mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, body).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        let body = r#"{"aktion":"starten","spalten":2,"zeilen":2,"ziel":3}"#;
        let r = mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, body).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        let start = r#"{"aktion":"starten","spalten":2,"zeilen":2,"ziel":1}"#;
        let r = mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, start).await;
        assert_eq!(r.status(), StatusCode::OK);

        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        let am_zug = le["runde"]["am_zug"].as_u64().unwrap();
        assert_eq!(le["runde"]["felder"].as_array().unwrap().len(), 4);
        let (dran, wartet) = if am_zug == 0 { (anna, ben) } else { (ben, anna) };
        let schuetze = if am_zug == 0 { "Anna" } else { "Ben" };

        // Das andere Team darf nicht waehlen, das Team am Zug schon
        let r =
            mit_header(&app, "POST", "/api/schiffe/team/schiessen", t, Some(wartet), r#"{"feld":0}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT);
        let r = mit_header(&app, "POST", "/api/schiffe/team/schiessen", t, Some(dran), r#"{"feld":3}"#).await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = mit_header(&app, "POST", "/api/schiffe/team/schiessen", t, Some(dran), r#"{"feld":2}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "erst entscheidet die Leitung");
        let sp = json(mit_header(&app, "GET", "/api/schiffe/team", t, Some(wartet), "").await).await;
        assert_eq!(sp["runde"]["offen"]["lage"], "B2");
        assert!(sp["runde"]["offen"]["name"].is_null(), "das befragte Team sieht den Namen nicht");
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert!(le["runde"]["offen"]["name"].is_string(), "die Leitung sieht den Namen");
        assert_eq!(le["runde"]["offen"]["von"], schuetze, "wer gewaehlt hat, ist sichtbar");

        // Richtig benannt: abgewehrt, das andere Team ist dran
        let body = r#"{"aktion":"entscheiden","treffer":false}"#;
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, body).await;
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert_eq!(le["runde"]["am_zug"].as_u64().unwrap(), 1 - am_zug);
        assert_eq!(le["runde"]["schuesse"][0]["treffer"], false);

        // Die Leitung waehlt stellvertretend; nicht benannt: Treffer, Ziel erreicht, Runde vorbei
        let r = mit_header(
            &app,
            "POST",
            "/api/schiffe/leitung/aktion",
            l,
            None,
            r#"{"aktion":"schiessen","feld":3}"#,
        )
        .await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "Feld schon gewaehlt");
        mit_header(
            &app,
            "POST",
            "/api/schiffe/leitung/aktion",
            l,
            None,
            r#"{"aktion":"schiessen","feld":0}"#,
        )
        .await;
        mit_header(
            &app,
            "POST",
            "/api/schiffe/leitung/aktion",
            l,
            None,
            r#"{"aktion":"entscheiden","treffer":true}"#,
        )
        .await;
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        let sieger = 1 - am_zug;
        assert_eq!(le["runde"]["laeuft"], false);
        assert_eq!(le["runde"]["ende"]["team"].as_u64(), Some(sieger));
        assert_eq!(le["teams"][sieger as usize]["siege"], 1);
        let sp = json(mit_header(&app, "GET", "/api/schiffe/team", t, Some(anna), "").await).await;
        assert!(sp["runde"]["schuesse"][1]["name"].is_string(), "nach Rundenende sehen Teams die Namen");
        assert_eq!(sp["runde"]["schuesse"][0]["von"], schuetze);
        assert!(sp["runde"]["schuesse"][1]["von"].is_null(), "stellvertretend von der Leitung");
        let r = mit_header(&app, "POST", "/api/schiffe/team/schiessen", t, Some(dran), r#"{"feld":1}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "nach Rundenende keine Markierungen mehr");

        // Korrektur der letzten Entscheidung oeffnet die Runde wieder und nimmt den Sieg zurueck
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, r#"{"aktion":"korrigieren"}"#).await;
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert_eq!(le["runde"]["laeuft"], true);
        assert_eq!(le["teams"][sieger as usize]["siege"], 0);
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, r#"{"aktion":"korrigieren"}"#).await;

        // Naechste Runde: der Verlierer beginnt, Historie ist weg
        let r = mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, start).await;
        assert_eq!(r.status(), StatusCode::OK);
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert_eq!(le["runde"]["nr"], 2);
        assert_eq!(le["runde"]["beginner"].as_u64(), Some(am_zug), "Verlierer beginnt");
        assert_eq!(le["runde"]["schuesse"].as_array().unwrap().len(), 0);

        // Teams umbenennen, Mitglied umsetzen, Uebersicht zeigt die Spielart
        let body = r#"{"aktion":"teams","namen":["Rot","Blau"]}"#;
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, body).await;
        let id = le["teams"][0]["mitglieder"][0]["id"].as_i64().unwrap();
        let body = format!(r#"{{"aktion":"team","teilnehmer":{id},"team":1}}"#);
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, &body).await;
        let le = json(mit_header(&app, "GET", "/api/schiffe/leitung", l, None, "").await).await;
        assert_eq!(le["teams"][1]["name"], "Blau");
        assert_eq!(le["teams"][1]["mitglieder"].as_array().unwrap().len(), 2);
        let ue = json(anfrage(&app, "GET", "/api/bingo/sitzungen", Some(&cookie), "").await).await;
        assert_eq!(ue["sitzungen"][0]["spielart"], "schiffe");

        let body = r#"{"aktion":"sitzung_beenden"}"#;
        mit_header(&app, "POST", "/api/schiffe/leitung/aktion", l, None, body).await;
        let r = mit_header(&app, "GET", "/api/schiffe/team", t, Some(anna), "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }

    /// Kleines PNG (rot, 4 x 4) als Base64, wie es die Oberflaeche schickt.
    const PNG_BASE64: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAQAAAAECAIAAAAmkwkpAAAAEElEQVR4nGP4z8AARwzEcQCukw/x0F8jngAAAABJRU5ErkJggg==";

    #[tokio::test]
    async fn online_memory_ablauf_mit_hinterlegtem_bild() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let vorlagen = dir.path().join("vorlagen");
        let pfade: Vec<std::path::PathBuf> = (0..3)
            .map(|i| {
                let pfad = vorlagen.join(format!("M{i}.svg"));
                std::fs::write(&pfad, r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="9" height="9"/></svg>"#).unwrap();
                pfad
            })
            .collect();
        let zeichen: Vec<serde_json::Value> =
            pfade.iter().map(|p| serde_json::json!({ "vorlage": { "art": "datei", "pfad": p } })).collect();
        let cookie = anmelden(&app).await;

        // Bild dauerhaft hinterlegen: nur mit Anmeldung, nur zu Vorlagen, nur echte Bilder
        let bild =
            |pfad: &std::path::Path, b: &str| serde_json::json!({ "pfad": pfad, "bild": b }).to_string();
        let gut = bild(&pfade[0], PNG_BASE64);
        let r = anfrage(&app, "POST", "/api/memory/bilder", None, &gut).await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        let r = anfrage(&app, "GET", "/api/memory/bilder/bild?vorlage=M0.svg", None, "").await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        for schlecht in [bild(&dir.path().join("daten/test.db"), PNG_BASE64), bild(&pfade[0], "PHN2Zy8+")] {
            let r = anfrage(&app, "POST", "/api/memory/bilder", Some(&cookie), &schlecht).await;
            assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        }
        let r = anfrage(&app, "POST", "/api/memory/bilder", Some(&cookie), &gut).await;
        assert_eq!(r.status(), StatusCode::OK);
        let liste = json(anfrage(&app, "GET", "/api/memory/bilder", Some(&cookie), "").await).await;
        assert_eq!(liste[0]["vorlage"], "M0.svg");
        assert_eq!(liste[0]["pfad"], serde_json::json!(pfade[0]), "Pfad wie im Katalog");
        let r = anfrage(&app, "GET", "/api/memory/bilder/bild?vorlage=M0.svg", Some(&cookie), "").await;
        assert_eq!(r.headers()[header::CONTENT_TYPE], "image/jpeg");

        // Zwei Spielsitzungen nacheinander: das Bild ist beide Male da, ohne es neu zu laden
        for modus in ["teams", "einzeln"] {
            let neu = serde_json::json!({ "zeichen": zeichen, "modus": modus }).to_string();
            let r = anfrage(&app, "POST", "/api/memory/sitzung", None, &neu).await;
            assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "Anlegen nur mit Zugangscode");
            let r = anfrage(&app, "POST", "/api/memory/sitzung", Some(&cookie), &neu).await;
            assert_eq!(r.status(), StatusCode::OK);
            let leitung = json(r).await["leitung"].as_str().unwrap().to_string();
            memory_sitzung_spielen(&app, &leitung, modus == "teams").await;
        }

        let body = r#"{"vorlage":"M0.svg"}"#;
        let r = anfrage(&app, "POST", "/api/memory/bilder/entfernen", Some(&cookie), body).await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = anfrage(&app, "POST", "/api/memory/bilder/entfernen", Some(&cookie), body).await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }

    /// Spielt eine Runde mit Anna und Ben bis zum Ende.
    async fn memory_sitzung_spielen(app: &Router, leitung: &str, teams: bool) {
        const AKTION: &str = "/api/memory/leitung/aktion";
        let l = ("x-bingo-leitung", leitung);
        let le = json(mit_header(app, "GET", "/api/memory/leitung", l, None, "").await).await;
        assert_eq!((le["anzahl_zeichen"].as_u64(), le["anzahl_bilder"].as_u64()), (Some(3), Some(1)));
        assert_eq!(le["einstellungen"]["paare"], 3, "hoechstens so viele wie Zeichen");
        let teilnahme = le["teilnahme"].as_str().unwrap().to_string();
        let t = ("x-bingo-teilnahme", teilnahme.as_str());
        let r = mit_header(app, "GET", "/api/schiffe/leitung", l, None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "andere Spielart");

        let start = r#"{"aktion":"starten","paare":3,"sekunden":1,"bilder":true}"#;
        if !teams {
            let r = mit_header(app, "POST", AKTION, l, None, start).await;
            assert_eq!(r.status(), StatusCode::CONFLICT, "noch niemand da");
        }
        let mut geraete = Vec::new();
        for name in ["Anna", "Ben"] {
            let body = format!(r#"{{"name":"{name}"}}"#);
            let r = mit_header(app, "POST", "/api/memory/beitreten", t, None, &body).await;
            assert_eq!(r.status(), StatusCode::OK);
            geraete.push(
                r.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string(),
            );
        }
        let zu_viele = r#"{"aktion":"starten","paare":4,"sekunden":1,"bilder":true}"#;
        let r = mit_header(app, "POST", AKTION, l, None, zu_viele).await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        let r = mit_header(app, "POST", AKTION, l, None, start).await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = mit_header(app, "POST", AKTION, l, None, r#"{"aktion":"modus","modus":"teams"}"#).await;
        assert_eq!(r.status(), StatusCode::CONFLICT, "Modus nur zwischen den Runden");

        let r = mit_header(app, "GET", "/api/memory/spieler/motive", t, None, "").await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN, "Motive nur fuer Beigetretene");
        let motive =
            json(mit_header(app, "GET", "/api/memory/spieler/motive", t, Some(&geraete[0]), "").await).await;
        assert_eq!(motive.as_array().unwrap().len(), 3);
        assert!(motive[0]["paarbild"].as_str().unwrap().starts_with("data:image/jpeg"));
        assert!(motive[1]["paarbild"].is_null(), "ohne Bild zeigt die Karte den Namen");

        let sp = json(mit_header(app, "GET", "/api/memory/spieler", t, Some(&geraete[0]), "").await).await;
        let runde = &sp["runde"];
        assert_eq!(runde["karten"].as_array().unwrap().len(), 6);
        assert!(runde["karten"].as_array().unwrap().iter().all(|k| k["zeichen"].is_null()), "alles verdeckt");
        let anna_dran = sp["ich"]["partei"] == runde["am_zug"];
        let (dran, wartet) = if anna_dran { (0, 1) } else { (1, 0) };
        let decke = |g: usize, karte: usize| {
            let (geraet, body) = (geraete[g].clone(), format!(r#"{{"karte":{karte}}}"#));
            async move {
                mit_header(app, "POST", "/api/memory/spieler/aufdecken", t, Some(&geraet), &body)
                    .await
                    .status()
            }
        };
        assert_eq!(decke(wartet, 0).await, StatusCode::CONFLICT, "nicht am Zug");
        assert_eq!(decke(dran, 0).await, StatusCode::OK);
        assert_eq!(decke(dran, 0).await, StatusCode::CONFLICT, "liegt schon offen");

        // Die Leitung spielt auf Zuruf weiter und merkt sich alles: jede Karte genau einmal umdrehen
        let mut gesehen: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
        for _ in 0..40 {
            let le = json(mit_header(app, "GET", "/api/memory/leitung", l, None, "").await).await;
            let r = &le["runde"];
            let karten = r["karten"].as_array().unwrap();
            for (i, k) in karten.iter().enumerate() {
                if let Some(z) = k["zeichen"].as_u64() {
                    gesehen.entry(z * 2 + u64::from(k["seite"] == "zeichen")).or_insert(i);
                }
            }
            if r["laeuft"] == false {
                assert_eq!(r["fertig"], true);
                assert!(!r["sieger"].as_array().unwrap().is_empty());
                let siege = |v: &serde_json::Value| -> u64 {
                    v.as_array().unwrap().iter().map(|x| x["siege"].as_u64().unwrap()).sum()
                };
                let liste = if teams { &le["teams"] } else { &le["teilnehmer"] };
                assert_eq!(siege(liste) as usize, r["sieger"].as_array().unwrap().len());
                let r = mit_header(app, "POST", AKTION, l, None, start).await;
                assert_eq!(r.status(), StatusCode::OK, "naechste Runde unter demselben Link");
                let r = mit_header(app, "POST", AKTION, l, None, r#"{"aktion":"sitzung_beenden"}"#).await;
                assert_eq!(r.status(), StatusCode::OK);
                return;
            }
            if r["wartet"] == true {
                mit_header(app, "POST", AKTION, l, None, r#"{"aktion":"weiter"}"#).await;
                continue;
            }
            let zu = |i: &usize| karten[*i]["zeichen"].is_null();
            let offen = r["offen"]
                .as_array()
                .unwrap()
                .first()
                .and_then(|i| karten[i.as_u64().unwrap() as usize]["zeichen"].as_u64());
            let bekannt = offen
                .and_then(|z| [z * 2, z * 2 + 1].iter().filter_map(|k| gesehen.get(k).copied()).find(&zu));
            let karte = bekannt
                .or_else(|| (0..karten.len()).filter(&zu).find(|i| !gesehen.values().any(|g| g == i)))
                .or_else(|| (0..karten.len()).find(&zu))
                .unwrap();
            let body = format!(r#"{{"aktion":"aufdecken","karte":{karte}}}"#);
            let r = mit_header(app, "POST", AKTION, l, None, &body).await;
            assert_eq!(r.status(), StatusCode::OK);
        }
        panic!("Runde wurde nicht fertig");
    }
}
