//! Web-Server des Taktische Zeichen Druckgenerators: dieselbe Oberflaeche wie die Desktop-App,
//! im Browser, fuer den Betrieb in einem Container (Docker, Dockhand auf der Synology).
//! Online-Spiele liefert der eigenstaendige Spiele-Server (`tz-spiele`).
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

/// Schema der Datenbank (nur anhaengen, nie aendern).
const MIGRATIONEN: &[&str] = &[SITZUNG_SCHEMA, FRUEHER_BINGO, BINGO_ENTFERNEN];

fn router(z: Arc<tz_server::Basis>) -> Router {
    server::router(z, None, Router::new(), Router::new(), "index.html")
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
        aufraeumen: |_| {},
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
    fn alte_bingo_tabellen_werden_entfernt() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("alt.db");
        // Stand vor der Trennung: Schema 2 mit einer Bingo-Tabelle
        Db::oeffnen(&pfad, &[SITZUNG_SCHEMA, "CREATE TABLE bingo_sitzung (id TEXT)"]).unwrap();
        let db = Db::oeffnen(&pfad, MIGRATIONEN).unwrap();
        let anzahl: i64 = db
            .mit(|c| {
                c.query_row("SELECT count(*) FROM sqlite_master WHERE name LIKE 'bingo_%'", [], |r| r.get(0))
            })
            .unwrap();
        assert_eq!(anzahl, 0);
    }

    #[tokio::test]
    async fn kein_online_bingo_mehr() {
        let dir = tempfile::tempdir().unwrap();
        let app = testserver(dir.path());
        let r = anfrage(&app, "GET", "/api/bingo/spieler", None, "").await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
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
}
