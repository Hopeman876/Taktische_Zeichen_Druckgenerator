//! Zeichen-Sets der Server in der Datenbank. Regeln und Datentypen: [`tz_befehle::sets`].

use axum::extract::{Path as UrlPfad, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use tz_befehle::sets::{
    eintraege_aus, inhalt, name_pruefen, Eintrag, SetName, SetZeile, NAME_VERGEBEN, SET_FEHLT,
};
use tz_core::spiel::SpielZeichen;

use crate::db::{Db, DbErgebnis};
use crate::zugang::jetzt;
use crate::Geteilt;

/// Schema-Schritt fuer die Sets (in `main.rs` der Server an die Migrationen angehaengt).
pub const SCHEMA: &str = "CREATE TABLE zeichen_set (
        id        INTEGER PRIMARY KEY,
        name      TEXT NOT NULL UNIQUE COLLATE NOCASE,
        zeichen   TEXT NOT NULL,
        geaendert INTEGER NOT NULL
    );";

#[derive(Deserialize)]
struct SetSpeichern {
    name: String,
    zeichen: Vec<SpielZeichen>,
}

fn fehler(status: StatusCode, text: impl Into<String>) -> Response {
    (status, Json(serde_json::json!({ "fehler": text.into() }))).into_response()
}

fn intern(e: String) -> Response {
    log::error!("{e}");
    fehler(StatusCode::INTERNAL_SERVER_ERROR, "Interner Fehler, bitte erneut versuchen.")
}

fn liste(db: &Db) -> DbErgebnis<Vec<SetZeile>> {
    db.mit(|c| {
        let mut st = c.prepare("SELECT id, name, zeichen, geaendert FROM zeichen_set ORDER BY name")?;
        let zeilen = st
            .query_map([], |r| {
                let zeichen: String = r.get(2)?;
                Ok(SetZeile {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    anzahl: serde_json::from_str::<Vec<Eintrag>>(&zeichen).map_or(0, |z| z.len()),
                    geaendert: r.get(3)?,
                })
            })?
            .collect();
        zeilen
    })
}

fn lesen(db: &Db, id: i64) -> DbErgebnis<Option<(String, Vec<Eintrag>)>> {
    db.mit(|c| {
        c.query_row("SELECT name, zeichen FROM zeichen_set WHERE id = ?1", [id], |r| {
            let text: String = r.get(1)?;
            Ok((r.get(0)?, serde_json::from_str(&text).unwrap_or_default()))
        })
        .optional()
    })
}

/// Speichert unter dem Namen (vorhandenes Set gleichen Namens wird ersetzt); liefert die id.
fn speichern(db: &Db, name: &str, eintraege: &[Eintrag], zeit: i64) -> DbErgebnis<i64> {
    let text = serde_json::to_string(eintraege).map_err(|e| e.to_string())?;
    db.mit(|c| {
        c.query_row(
            "INSERT INTO zeichen_set (name, zeichen, geaendert) VALUES (?1, ?2, ?3)
             ON CONFLICT(name) DO UPDATE SET zeichen = excluded.zeichen, geaendert = excluded.geaendert
             RETURNING id",
            params![name, text, zeit],
            |r| r.get(0),
        )
    })
}

/// `GET /api/spiele/sets`
async fn alle(State(z): State<Geteilt>) -> Response {
    match liste(&z.db) {
        Ok(l) => Json(l).into_response(),
        Err(e) => intern(e),
    }
}

/// `GET /api/spiele/sets/{id}`: Zeichen mit aufgeloesten Pfaden.
async fn laden(State(z): State<Geteilt>, UrlPfad(id): UrlPfad<i64>) -> Response {
    let (name, eintraege) = match lesen(&z.db, id) {
        Ok(Some(x)) => x,
        Ok(None) => return fehler(StatusCode::NOT_FOUND, SET_FEHLT),
        Err(e) => return intern(e),
    };
    Json(inhalt(&z.konfig.vorlagen, id, name, eintraege)).into_response()
}

/// `POST /api/spiele/sets`: speichern (gleicher Name = ersetzen).
async fn neu(State(z): State<Geteilt>, Json(a): Json<SetSpeichern>) -> Response {
    let name = match name_pruefen(&a.name) {
        Ok(n) => n,
        Err(e) => return fehler(StatusCode::BAD_REQUEST, e),
    };
    let eintraege = match eintraege_aus(&z.konfig.vorlagen, &a.zeichen) {
        Ok(e) => e,
        Err(e) => return fehler(StatusCode::BAD_REQUEST, e),
    };
    match speichern(&z.db, &name, &eintraege, jetzt()) {
        Ok(id) => Json(SetName { id, name }).into_response(),
        Err(e) => intern(e),
    }
}

#[derive(Deserialize)]
struct Umbenennen {
    name: String,
}

/// `POST /api/spiele/sets/{id}/name`
async fn umbenennen(
    State(z): State<Geteilt>,
    UrlPfad(id): UrlPfad<i64>,
    Json(a): Json<Umbenennen>,
) -> Response {
    let name = match name_pruefen(&a.name) {
        Ok(n) => n,
        Err(e) => return fehler(StatusCode::BAD_REQUEST, e),
    };
    let ergebnis = z.db.mit(|c| {
        c.execute(
            "UPDATE zeichen_set SET name = ?2, geaendert = ?3 WHERE id = ?1",
            params![id, name, jetzt()],
        )
    });
    match ergebnis {
        Ok(0) => fehler(StatusCode::NOT_FOUND, SET_FEHLT),
        Ok(_) => Json(SetName { id, name }).into_response(),
        Err(e) if e.contains("UNIQUE") => fehler(StatusCode::CONFLICT, NAME_VERGEBEN),
        Err(e) => intern(e),
    }
}

/// `DELETE /api/spiele/sets/{id}`
async fn loeschen(State(z): State<Geteilt>, UrlPfad(id): UrlPfad<i64>) -> Response {
    match z.db.mit(|c| c.execute("DELETE FROM zeichen_set WHERE id = ?1", [id])) {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => intern(e),
    }
}

/// Routen der Sets, alle nur mit Zugangscode.
pub fn routen(z: Geteilt) -> Router {
    Router::new()
        .route("/api/spiele/sets", get(alle).post(neu))
        .route("/api/spiele/sets/{id}", get(laden).delete(loeschen))
        .route("/api/spiele/sets/{id}/name", post(umbenennen))
        .with_state(z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::befehle::{vorlage_absolut, vorlage_relativ};

    #[test]
    fn pfade_bleiben_im_vorlagenordner() {
        let dir = tempfile::tempdir().unwrap();
        let vorlagen = dir.path().join("vorlagen");
        std::fs::create_dir_all(vorlagen.join("THW")).unwrap();
        std::fs::write(vorlagen.join("THW/GKW.svg"), "x").unwrap();
        std::fs::write(dir.path().join("geheim.svg"), "x").unwrap();
        assert_eq!(vorlage_relativ(&vorlagen, &vorlagen.join("THW/GKW.svg")).unwrap(), "THW/GKW.svg");
        assert!(vorlage_relativ(&vorlagen, &dir.path().join("geheim.svg")).is_err());
        assert!(vorlage_absolut(&vorlagen, "THW/GKW.svg").is_some());
        assert!(vorlage_absolut(&vorlagen, "../geheim.svg").is_none(), "kein Ausbruch mit ..");
        assert!(vorlage_absolut(&vorlagen, "/etc/passwd").is_none());
        assert!(vorlage_absolut(&vorlagen, "THW/fehlt.svg").is_none());
    }

    #[test]
    fn speichern_ersetzt_gleichen_namen() {
        let db = Db::im_speicher(&[crate::db::SITZUNG_SCHEMA, SCHEMA]).unwrap();
        let e = |p: &str| Eintrag { pfad: p.into(), name: None };
        let a = speichern(&db, "Grundausbildung", &[e("a.svg")], 1).unwrap();
        let b = speichern(&db, "grundausbildung", &[e("a.svg"), e("b.svg")], 2).unwrap();
        assert_eq!(a, b, "gleicher Name (ohne Gross/klein) ersetzt");
        let l = liste(&db).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].anzahl, 2);
        assert_eq!(lesen(&db, a).unwrap().unwrap().1.len(), 2);
    }
}
