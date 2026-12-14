//! Benannte Zeichen-Sets (z. B. „Grundausbildung“) zum Wiederverwenden in allen Spielen.
//!
//! Gespeichert werden Pfade **relativ** zum Vorlagenordner und die (korrigierten) Namen auf den
//! Karten. Fehlt eine Datei beim Laden, wird sie gemeldet und uebersprungen.

use std::path::{Component, Path, PathBuf};

use axum::extract::{Path as UrlPfad, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tz_core::katalog::VorlageRef;
use tz_core::spiel::SpielZeichen;
use tz_server::befehle::im_ordner;
use tz_server::db::{Db, DbErgebnis};
use tz_server::zugang::jetzt;

use crate::zustand::Geteilt;

/// Laengster Name eines Sets (Zeichen).
const MAX_NAME: usize = 60;
/// Hoechstens so viele Zeichen je Set (wie beim Anlegen einer Spielsitzung).
const MAX_ZEICHEN: usize = 500;

/// Schema-Schritt fuer die Sets (in `main.rs` an die Migrationen angehaengt).
pub const SCHEMA: &str = "CREATE TABLE zeichen_set (
        id        INTEGER PRIMARY KEY,
        name      TEXT NOT NULL UNIQUE COLLATE NOCASE,
        zeichen   TEXT NOT NULL,
        geaendert INTEGER NOT NULL
    );";

/// Ein Zeichen im Set, wie es gespeichert wird.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
struct Eintrag {
    /// Pfad relativ zum Vorlagenordner, mit `/` getrennt.
    pfad: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

#[derive(Serialize)]
pub struct SetZeile {
    id: i64,
    name: String,
    anzahl: usize,
    geaendert: i64,
}

#[derive(Serialize)]
pub struct SetInhalt {
    id: i64,
    name: String,
    zeichen: Vec<SpielZeichen>,
    /// Vorlagen, die es nicht mehr gibt (relative Pfade).
    fehlend: Vec<String>,
}

#[derive(Deserialize)]
pub struct SetSpeichern {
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

fn name_pruefen(name: &str) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.chars().count() {
        0 => Err("Bitte einen Namen für das Set eingeben.".into()),
        n if n > MAX_NAME => Err(format!("Der Name darf höchstens {MAX_NAME} Zeichen lang sein.")),
        _ if name.chars().any(char::is_control) => Err("Der Name enthält unzulässige Zeichen.".into()),
        _ => Ok(name),
    }
}

/// Absoluten Vorlagenpfad in einen relativen umwandeln (nur innerhalb des Vorlagenordners).
fn relativ(vorlagen: &Path, pfad: &Path) -> Result<String, String> {
    let echt = im_ordner(vorlagen, pfad)?;
    let basis = vorlagen.canonicalize().map_err(|e| e.to_string())?;
    let rel = echt.strip_prefix(&basis).map_err(|e| e.to_string())?;
    Ok(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// Relativen Pfad wieder aufloesen; `None`, wenn er nicht (mehr) im Vorlagenordner liegt.
fn absolut(vorlagen: &Path, rel: &str) -> Option<PathBuf> {
    let teil = Path::new(rel);
    if teil.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    im_ordner(vorlagen, &vorlagen.join(teil)).ok()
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
pub async fn alle(State(z): State<Geteilt>) -> Response {
    match liste(&z.db) {
        Ok(l) => Json(l).into_response(),
        Err(e) => intern(e),
    }
}

/// `GET /api/spiele/sets/{id}`: Zeichen mit aufgeloesten Pfaden.
pub async fn laden(State(z): State<Geteilt>, UrlPfad(id): UrlPfad<i64>) -> Response {
    let (name, eintraege) = match lesen(&z.db, id) {
        Ok(Some(x)) => x,
        Ok(None) => return fehler(StatusCode::NOT_FOUND, "Dieses Set gibt es nicht (mehr)."),
        Err(e) => return intern(e),
    };
    let mut zeichen = Vec::new();
    let mut fehlend = Vec::new();
    for e in eintraege {
        match absolut(&z.konfig.vorlagen, &e.pfad) {
            Some(pfad) => zeichen.push(SpielZeichen { vorlage: VorlageRef::Datei { pfad }, name: e.name }),
            None => fehlend.push(e.pfad),
        }
    }
    Json(SetInhalt { id, name, zeichen, fehlend }).into_response()
}

/// `POST /api/spiele/sets`: speichern (gleicher Name = ersetzen).
pub async fn neu(State(z): State<Geteilt>, Json(a): Json<SetSpeichern>) -> Response {
    let name = match name_pruefen(&a.name) {
        Ok(n) => n,
        Err(e) => return fehler(StatusCode::BAD_REQUEST, e),
    };
    if a.zeichen.is_empty() || a.zeichen.len() > MAX_ZEICHEN {
        return fehler(StatusCode::BAD_REQUEST, format!("Ein Set braucht 1 bis {MAX_ZEICHEN} Zeichen."));
    }
    let mut eintraege = Vec::with_capacity(a.zeichen.len());
    for s in &a.zeichen {
        let VorlageRef::Datei { pfad } = &s.vorlage else {
            return fehler(StatusCode::BAD_REQUEST, "Blanko-Vorlagen lassen sich nicht speichern.");
        };
        match relativ(&z.konfig.vorlagen, pfad) {
            Ok(rel) => eintraege.push(Eintrag {
                pfad: rel,
                name: s.name.clone().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
            }),
            Err(e) => return fehler(StatusCode::BAD_REQUEST, e),
        }
    }
    match speichern(&z.db, &name, &eintraege, jetzt()) {
        Ok(id) => Json(serde_json::json!({ "id": id, "name": name })).into_response(),
        Err(e) => intern(e),
    }
}

#[derive(Deserialize)]
pub struct Umbenennen {
    name: String,
}

/// `POST /api/spiele/sets/{id}/name`
pub async fn umbenennen(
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
        Ok(0) => fehler(StatusCode::NOT_FOUND, "Dieses Set gibt es nicht (mehr)."),
        Ok(_) => Json(serde_json::json!({ "id": id, "name": name })).into_response(),
        Err(e) if e.contains("UNIQUE") => {
            fehler(StatusCode::CONFLICT, "Ein Set mit diesem Namen gibt es schon.")
        }
        Err(e) => intern(e),
    }
}

/// `DELETE /api/spiele/sets/{id}`
pub async fn loeschen(State(z): State<Geteilt>, UrlPfad(id): UrlPfad<i64>) -> Response {
    match z.db.mit(|c| c.execute("DELETE FROM zeichen_set WHERE id = ?1", [id])) {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => intern(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade_bleiben_im_vorlagenordner() {
        let dir = tempfile::tempdir().unwrap();
        let vorlagen = dir.path().join("vorlagen");
        std::fs::create_dir_all(vorlagen.join("THW")).unwrap();
        std::fs::write(vorlagen.join("THW/GKW.svg"), "x").unwrap();
        std::fs::write(dir.path().join("geheim.svg"), "x").unwrap();
        assert_eq!(relativ(&vorlagen, &vorlagen.join("THW/GKW.svg")).unwrap(), "THW/GKW.svg");
        assert!(relativ(&vorlagen, &dir.path().join("geheim.svg")).is_err());
        assert!(absolut(&vorlagen, "THW/GKW.svg").is_some());
        assert!(absolut(&vorlagen, "../geheim.svg").is_none(), "kein Ausbruch mit ..");
        assert!(absolut(&vorlagen, "/etc/passwd").is_none());
        assert!(absolut(&vorlagen, "THW/fehlt.svg").is_none());
    }

    #[test]
    fn speichern_ersetzt_gleichen_namen() {
        let db = Db::im_speicher(&[tz_server::db::SITZUNG_SCHEMA, SCHEMA]).unwrap();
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
