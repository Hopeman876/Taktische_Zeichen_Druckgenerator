//! SQLite-Datenbank: Sitzungen (spaeter auch die Online-Bingo-Runden).
//!
//! Gespeichert wird nur der SHA-256-Hash eines Sitzungs-Tokens, nie das Token selbst.
//! Das Schema wird ueber `PRAGMA user_version` additiv fortgeschrieben.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension};

/// Schritte des Schemas; Index + 1 = `user_version` nach dem Schritt. Nur anhaengen, nie aendern.
const MIGRATIONEN: &[&str] = &["CREATE TABLE sitzung (
        token_hash TEXT PRIMARY KEY,
        angelegt   INTEGER NOT NULL,
        ablauf     INTEGER NOT NULL
    );
    CREATE INDEX sitzung_ablauf ON sitzung(ablauf);"];

/// Gemeinsam genutzte Verbindung (Zugriffe sind kurz, ein Mutex genuegt).
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

pub type DbErgebnis<T> = Result<T, String>;

fn fehler(e: impl std::fmt::Display) -> String {
    format!("Datenbank: {e}")
}

impl Db {
    pub fn oeffnen(pfad: &Path) -> DbErgebnis<Self> {
        let verbindung = Connection::open(pfad).map_err(fehler)?;
        Self::einrichten(verbindung)
    }

    #[cfg(test)]
    pub fn im_speicher() -> DbErgebnis<Self> {
        Self::einrichten(Connection::open_in_memory().map_err(fehler)?)
    }

    fn einrichten(verbindung: Connection) -> DbErgebnis<Self> {
        verbindung
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
            .map_err(fehler)?;
        let stand: usize =
            verbindung.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).map_err(fehler)? as usize;
        for (i, sql) in MIGRATIONEN.iter().enumerate().skip(stand) {
            verbindung
                .execute_batch(&format!("BEGIN; {sql}; PRAGMA user_version = {}; COMMIT;", i + 1))
                .map_err(fehler)?;
            log::info!("Datenbank auf Schema {} gebracht", i + 1);
        }
        Ok(Self(Arc::new(Mutex::new(verbindung))))
    }

    fn mit<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> DbErgebnis<T> {
        let verbindung = self.0.lock().map_err(|_| "Datenbank: Sperre verloren".to_string())?;
        f(&verbindung).map_err(fehler)
    }

    /// Antwortet die Datenbank? (Healthcheck)
    pub fn pruefen(&self) -> DbErgebnis<()> {
        self.mit(|c| c.query_row("SELECT 1", [], |_| Ok(())))
    }

    pub fn sitzung_anlegen(&self, token_hash: &str, jetzt: i64, ablauf: i64) -> DbErgebnis<()> {
        self.mit(|c| {
            c.execute(
                "INSERT INTO sitzung (token_hash, angelegt, ablauf) VALUES (?1, ?2, ?3)",
                params![token_hash, jetzt, ablauf],
            )
            .map(|_| ())
        })
    }

    /// Gibt es eine noch gueltige Sitzung mit diesem Hash?
    pub fn sitzung_gueltig(&self, token_hash: &str, jetzt: i64) -> DbErgebnis<bool> {
        self.mit(|c| {
            c.query_row(
                "SELECT 1 FROM sitzung WHERE token_hash = ?1 AND ablauf > ?2",
                params![token_hash, jetzt],
                |_| Ok(()),
            )
            .optional()
            .map(|r| r.is_some())
        })
    }

    pub fn sitzung_loeschen(&self, token_hash: &str) -> DbErgebnis<()> {
        self.mit(|c| c.execute("DELETE FROM sitzung WHERE token_hash = ?1", [token_hash]).map(|_| ()))
    }

    /// Loescht abgelaufene Sitzungen; liefert die Anzahl.
    pub fn aufraeumen(&self, jetzt: i64) -> DbErgebnis<usize> {
        self.mit(|c| c.execute("DELETE FROM sitzung WHERE ablauf <= ?1", [jetzt]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitzung_lebt_bis_zum_ablauf() {
        let db = Db::im_speicher().unwrap();
        db.pruefen().unwrap();
        db.sitzung_anlegen("abc", 100, 200).unwrap();
        assert!(db.sitzung_gueltig("abc", 150).unwrap());
        assert!(!db.sitzung_gueltig("abc", 200).unwrap(), "abgelaufen");
        assert!(!db.sitzung_gueltig("xyz", 150).unwrap());
        assert_eq!(db.aufraeumen(250).unwrap(), 1);
        db.sitzung_anlegen("neu", 100, 200).unwrap();
        db.sitzung_loeschen("neu").unwrap();
        assert!(!db.sitzung_gueltig("neu", 150).unwrap());
    }

    #[test]
    fn migration_ist_wiederholbar() {
        let dir = tempfile::tempdir().unwrap();
        let pfad = dir.path().join("t.db");
        Db::oeffnen(&pfad).unwrap().sitzung_anlegen("a", 1, 9).unwrap();
        let db = Db::oeffnen(&pfad).unwrap();
        assert!(db.sitzung_gueltig("a", 2).unwrap(), "Daten bleiben beim zweiten Start erhalten");
    }
}
