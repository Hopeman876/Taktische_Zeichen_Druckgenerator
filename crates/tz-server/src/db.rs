//! SQLite-Datenbank der Server: Sitzungen der Anmeldung; weitere Tabellen bringt jeder Server
//! ueber seine eigene Liste von Migrationen mit.
//!
//! Gespeichert wird nur der SHA-256-Hash eines Sitzungs-Tokens, nie das Token selbst.
//! Das Schema wird ueber `PRAGMA user_version` additiv fortgeschrieben.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension};

use crate::sicherung::{self, Ergebnis};

/// Erster Schritt jedes Schemas: Sitzungen der Anmeldung mit dem Zugangscode.
/// Jeder Server haengt seine eigenen Schritte an (Index + 1 = `user_version`; nur anhaengen,
/// nie aendern).
pub const SITZUNG_SCHEMA: &str = "CREATE TABLE sitzung (
        token_hash TEXT PRIMARY KEY,
        angelegt   INTEGER NOT NULL,
        ablauf     INTEGER NOT NULL
    );
    CREATE INDEX sitzung_ablauf ON sitzung(ablauf);";

/// Gemeinsam genutzte Verbindung (Zugriffe sind kurz, ein Mutex genuegt).
#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

pub type DbErgebnis<T> = Result<T, String>;

pub fn fehler(e: impl std::fmt::Display) -> String {
    format!("Datenbank: {e}")
}

impl Db {
    /// Oeffnet die Datenbank und bringt sie auf den Stand von `migrationen`
    /// (erster Eintrag: [`SITZUNG_SCHEMA`]).
    pub fn oeffnen(pfad: &Path, migrationen: &[&str]) -> DbErgebnis<Self> {
        let verbindung = Connection::open(pfad).map_err(fehler)?;
        Self::einrichten(verbindung, migrationen)
    }

    /// Datenbank im Speicher (Tests).
    pub fn im_speicher(migrationen: &[&str]) -> DbErgebnis<Self> {
        Self::einrichten(Connection::open_in_memory().map_err(fehler)?, migrationen)
    }

    fn einrichten(verbindung: Connection, migrationen: &[&str]) -> DbErgebnis<Self> {
        verbindung
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
            .map_err(fehler)?;
        let stand: usize =
            verbindung.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).map_err(fehler)? as usize;
        for (i, sql) in migrationen.iter().enumerate().skip(stand) {
            verbindung
                .execute_batch(&format!("BEGIN; {sql}; PRAGMA user_version = {}; COMMIT;", i + 1))
                .map_err(fehler)?;
            log::info!("Datenbank auf Schema {} gebracht", i + 1);
        }
        Ok(Self(Arc::new(Mutex::new(verbindung))))
    }

    pub fn mit<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> DbErgebnis<T> {
        let verbindung = self.0.lock().map_err(|_| "Datenbank: Sperre verloren".to_string())?;
        f(&verbindung).map_err(fehler)
    }

    /// Sicherungskopie nach `<daten>/sicherung/<datei>` (siehe [`crate::sicherung`]).
    /// `stand`: Aenderungszaehler der letzten Sicherung; ist er gleich, entfaellt jeder Dateizugriff.
    /// Liefert den aktuellen Zaehler fuer den naechsten Lauf.
    pub fn sichern(&self, daten: &Path, datei: &str, stand: Option<u64>) -> DbErgebnis<(u64, Ergebnis)> {
        let verbindung = self.0.lock().map_err(|_| "Datenbank: Sperre verloren".to_string())?;
        let aktuell = verbindung.total_changes();
        if stand == Some(aktuell) {
            return Ok((aktuell, Ergebnis::Unveraendert));
        }
        sicherung::sichern(&verbindung, daten, datei).map(|e| (aktuell, e))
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
        let db = Db::im_speicher(&[SITZUNG_SCHEMA]).unwrap();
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
        Db::oeffnen(&pfad, &[SITZUNG_SCHEMA]).unwrap().sitzung_anlegen("a", 1, 9).unwrap();
        let db = Db::oeffnen(&pfad, &[SITZUNG_SCHEMA]).unwrap();
        assert!(db.sitzung_gueltig("a", 2).unwrap(), "Daten bleiben beim zweiten Start erhalten");
    }
}
