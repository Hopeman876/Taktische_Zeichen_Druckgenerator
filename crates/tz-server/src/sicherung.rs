//! Datensicherung der Server-Datenbank, abgestimmt auf Hyper Backup (Synology) und aehnliche
//! versionierende Werkzeuge.
//!
//! - **Sicherung:** konsistente Kopie ueber die Online-Backup-Funktion von SQLite nach
//!   `<DATA_DIR>/sicherung/<datei>`, waehrend der Server laeuft. Immer derselbe Dateiname, eine
//!   einzelne Datei ohne `-wal`/`-shm`. Hat sich der Inhalt nicht geaendert, bleibt die Datei
//!   unberuehrt (Hyper Backup erkennt sie als unveraendert). Versionen verwaltet das
//!   Sicherungswerkzeug, nicht der Server.
//! - **Wiederherstellung:** liegt beim Start `<DATA_DIR>/wiederherstellen/<datei>`, wird sie
//!   geprueft und eingesetzt; die bisherige Datenbank bleibt als `<name>-vor-wiederherstellung.db`
//!   erhalten. Aeltere Sicherungen bringen die Migrationen danach auf den aktuellen Stand.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::backup::NO_PROGRESS;
use rusqlite::{Connection, OpenFlags, MAIN_DB};

/// Ordner der Sicherungskopie im Datenordner (diesen mit Hyper Backup sichern).
pub const SICHERUNG_ORDNER: &str = "sicherung";
/// Ordner, in den eine Sicherung zum Wiederherstellen gelegt wird.
pub const WIEDERHERSTELLEN_ORDNER: &str = "wiederherstellen";
/// Namenszusatz der beiseitegelegten Datenbank nach einer Wiederherstellung.
const VOR_WIEDERHERSTELLUNG: &str = "-vor-wiederherstellung";
/// Endung der Zwischendateien (im Datenordner, nicht im Sicherungsordner).
const ZWISCHEN_SICHERUNG: &str = ".sicherung-neu";
const ZWISCHEN_WIEDERHERSTELLUNG: &str = ".wiederherstellung-neu";
/// Wartezeit, wenn die Datenbank gerade gesperrt ist (Befehl `sicherung` neben dem Server).
const BUSY_TIMEOUT_MS: u32 = 5000;

/// Ergebnis eines Sicherungslaufs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ergebnis {
    /// Neue Sicherungskopie geschrieben.
    Geschrieben,
    /// Inhalt gleich geblieben, vorhandene Kopie unberuehrt.
    Unveraendert,
}

fn fehler(e: impl std::fmt::Display) -> String {
    format!("Sicherung: {e}")
}

/// Pfad der Sicherungskopie: `<daten>/sicherung/<datei>`.
pub fn sicherungsdatei(daten: &Path, datei: &str) -> PathBuf {
    daten.join(SICHERUNG_ORDNER).join(datei)
}

/// Legt Sicherungs- und Wiederherstellungsordner an (sichtbar in der File Station).
pub fn ordner_anlegen(daten: &Path) -> Result<(), String> {
    for ordner in [SICHERUNG_ORDNER, WIEDERHERSTELLEN_ORDNER] {
        let pfad = daten.join(ordner);
        fs::create_dir_all(&pfad).map_err(|e| fehler(format!("{} nicht anlegbar: {e}", pfad.display())))?;
    }
    Ok(())
}

fn loeschen_falls_da(pfad: &Path) -> Result<(), String> {
    match fs::remove_file(pfad) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(fehler(format!("{} nicht loeschbar: {e}", pfad.display())))
        }
        _ => Ok(()),
    }
}

/// Stellt eine Datei auf Rollback-Journal um: eine einzelne Datei ohne `-wal`/`-shm`.
fn als_einzeldatei(pfad: &Path) -> rusqlite::Result<()> {
    let c = Connection::open(pfad)?;
    c.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get::<_, String>(0))?;
    Ok(())
}

/// Schreibt eine konsistente Kopie der offenen Datenbank `quelle` nach
/// `<daten>/sicherung/<datei>`, aber nur, wenn sie sich inhaltlich von der vorhandenen unterscheidet.
pub fn sichern(quelle: &Connection, daten: &Path, datei: &str) -> Result<Ergebnis, String> {
    let ziel = sicherungsdatei(daten, datei);
    if let Some(ordner) = ziel.parent() {
        fs::create_dir_all(ordner).map_err(fehler)?;
    }
    // Zwischendatei im Datenordner: der Sicherungsordner enthaelt nie halbe Dateien.
    let neu = daten.join(format!(".{datei}{ZWISCHEN_SICHERUNG}"));
    loeschen_falls_da(&neu)?;
    let ergebnis = (|| {
        quelle.backup(MAIN_DB, &neu, NO_PROGRESS).map_err(fehler)?;
        als_einzeldatei(&neu).map_err(fehler)?;
        // Seiten werden 1:1 kopiert: gleicher Inhalt ergibt dieselben Bytes.
        if ziel.is_file() && fs::read(&ziel).map_err(fehler)? == fs::read(&neu).map_err(fehler)? {
            loeschen_falls_da(&neu)?;
            return Ok(Ergebnis::Unveraendert);
        }
        fs::rename(&neu, &ziel).map_err(fehler)?;
        Ok(Ergebnis::Geschrieben)
    })();
    if ergebnis.is_err() {
        let _ = fs::remove_file(&neu);
    }
    ergebnis
}

/// Befehl `sicherung` (z. B. `docker exec <container> /app/tz-web sicherung`): sichert die
/// Datenbank neben dem laufenden Server.
pub fn sichern_datei(daten: &Path, datei: &str) -> Result<Ergebnis, String> {
    let pfad = daten.join(datei);
    if !pfad.is_file() {
        return Err(fehler(format!("Datenbank {} nicht gefunden (DATA_DIR pruefen)", pfad.display())));
    }
    let c = Connection::open_with_flags(
        &pfad,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(fehler)?;
    c.busy_timeout(std::time::Duration::from_millis(u64::from(BUSY_TIMEOUT_MS))).map_err(fehler)?;
    sichern(&c, daten, datei)
}

/// Prueft eine Sicherung: lesbar, unbeschaedigt, von diesem Server und nicht neuer als die App.
fn pruefen(pfad: &Path, schema_stand: usize) -> Result<(), String> {
    als_einzeldatei(pfad).map_err(|e| format!("keine lesbare SQLite-Datenbank ({e})"))?;
    let c = Connection::open_with_flags(pfad, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
    let integritaet: String = c
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| format!("nicht pruefbar ({e})"))?;
    if integritaet != "ok" {
        return Err(format!("beschaedigt ({integritaet})"));
    }
    let stand: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let sitzung: bool = c
        .query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'sitzung'", [], |r| {
            r.get::<_, i64>(0).map(|n| n > 0)
        })
        .map_err(|e| e.to_string())?;
    if stand < 1 || !sitzung {
        return Err("keine Datenbank dieses Servers".into());
    }
    if usize::try_from(stand).map_or(true, |s| s > schema_stand) {
        return Err(format!(
            "Schema {stand} ist neuer als diese Version der App (kennt {schema_stand}); erst die App aktualisieren"
        ));
    }
    Ok(())
}

/// Bringt die WAL-Datei in die Datenbank ein und schliesst sie (danach genuegt die Hauptdatei).
fn abschliessen(pfad: &Path) -> rusqlite::Result<()> {
    let c = Connection::open(pfad)?;
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    c.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get::<_, String>(0))?;
    Ok(())
}

fn mit_zusatz(pfad: &Path, zusatz: &str) -> PathBuf {
    let mut s = pfad.as_os_str().to_os_string();
    s.push(zusatz);
    PathBuf::from(s)
}

/// Beim Start vor dem Oeffnen der Datenbank: setzt `<daten>/wiederherstellen/<datei>` ein, falls
/// vorhanden. Liefert `true`, wenn wiederhergestellt wurde. Fehler brechen den Start ab, die
/// bisherige Datenbank bleibt dann unveraendert.
pub fn wiederherstellen(daten: &Path, datei: &str, schema_stand: usize) -> Result<bool, String> {
    let ordner = daten.join(WIEDERHERSTELLEN_ORDNER);
    let Ok(eintraege) = fs::read_dir(&ordner) else {
        return Ok(false);
    };
    let mut dateien: Vec<String> = eintraege
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    if dateien.is_empty() {
        return Ok(false);
    }
    dateien.sort();
    if dateien != [datei] {
        return Err(format!(
            "Wiederherstellung: Im Ordner {WIEDERHERSTELLEN_ORDNER}/ darf nur die Datei {datei} liegen \
             (gefunden: {}). Bitte bereinigen und neu starten.",
            dateien.join(", ")
        ));
    }
    let kandidat = ordner.join(datei);
    let neu = daten.join(format!(".{datei}{ZWISCHEN_WIEDERHERSTELLUNG}"));
    loeschen_falls_da(&neu)?;
    fs::copy(&kandidat, &neu)
        .map_err(|e| format!("Wiederherstellung: {} nicht lesbar: {e}", kandidat.display()))?;
    if let Err(grund) = pruefen(&neu, schema_stand) {
        let _ = fs::remove_file(&neu);
        return Err(format!("Wiederherstellung abgebrochen: {} ist {grund}", kandidat.display()));
    }

    let live = daten.join(datei);
    if live.is_file() {
        abschliessen(&live)
            .map_err(|e| format!("Wiederherstellung: aktuelle Datenbank nicht abschliessbar: {e}"))?;
        let stamm = datei.strip_suffix(".db").unwrap_or(datei);
        let beiseite = daten.join(format!("{stamm}{VOR_WIEDERHERSTELLUNG}.db"));
        fs::rename(&live, &beiseite).map_err(fehler)?;
        log::warn!("Wiederherstellung: bisherige Datenbank liegt jetzt in {}", beiseite.display());
    }
    for zusatz in ["-wal", "-shm"] {
        loeschen_falls_da(&mit_zusatz(&live, zusatz))?;
    }
    fs::rename(&neu, &live).map_err(fehler)?;
    loeschen_falls_da(&kandidat)?;
    log::warn!("Wiederherstellung: Datenbank aus {} eingesetzt", kandidat.display());
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Db, SITZUNG_SCHEMA};

    const DATEI: &str = "test.db";
    const ZUSATZ: &str = "CREATE TABLE notiz (text TEXT NOT NULL)";

    fn db(daten: &Path) -> Db {
        Db::oeffnen(&daten.join(DATEI), &[SITZUNG_SCHEMA, ZUSATZ]).unwrap()
    }

    fn notiz(db: &Db, text: &str) {
        db.mit(|c| c.execute("INSERT INTO notiz (text) VALUES (?1)", [text])).unwrap();
    }

    fn notizen(pfad: &Path) -> Vec<String> {
        let c = Connection::open(pfad).unwrap();
        let mut s = c.prepare("SELECT text FROM notiz ORDER BY rowid").unwrap();
        s.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    }

    #[test]
    fn sichert_nur_bei_aenderung_als_einzeldatei() {
        let dir = tempfile::tempdir().unwrap();
        let daten = dir.path();
        let db = db(daten);
        notiz(&db, "eins");
        assert_eq!(db.mit(|c| Ok(sichern(c, daten, DATEI))).unwrap(), Ok(Ergebnis::Geschrieben));
        let ziel = sicherungsdatei(daten, DATEI);
        assert!(!mit_zusatz(&ziel, "-wal").exists(), "keine WAL-Datei im Sicherungsordner");
        let zeit = fs::metadata(&ziel).unwrap().modified().unwrap();

        // Ohne Aenderung bleibt die Datei unberuehrt
        assert_eq!(db.mit(|c| Ok(sichern(c, daten, DATEI))).unwrap(), Ok(Ergebnis::Unveraendert));
        assert_eq!(fs::metadata(&ziel).unwrap().modified().unwrap(), zeit);
        // auch ueber den Befehl neben dem laufenden Server
        assert_eq!(sichern_datei(daten, DATEI), Ok(Ergebnis::Unveraendert));

        notiz(&db, "zwei");
        assert_eq!(db.mit(|c| Ok(sichern(c, daten, DATEI))).unwrap(), Ok(Ergebnis::Geschrieben));
        assert_eq!(notizen(&ziel), ["eins", "zwei"]);
        let rest: Vec<_> = fs::read_dir(daten.join(SICHERUNG_ORDNER)).unwrap().collect();
        assert_eq!(rest.len(), 1, "nur die eine Sicherungsdatei");
    }

    #[test]
    fn stellt_wieder_her_und_legt_alte_beiseite() {
        let dir = tempfile::tempdir().unwrap();
        let daten = dir.path();
        ordner_anlegen(daten).unwrap();
        assert!(!wiederherstellen(daten, DATEI, 2).unwrap(), "nichts zu tun");
        {
            let db = db(daten);
            notiz(&db, "alt");
            db.mit(|c| Ok(sichern(c, daten, DATEI))).unwrap().unwrap();
            notiz(&db, "spaeter");
        }
        fs::copy(sicherungsdatei(daten, DATEI), daten.join(WIEDERHERSTELLEN_ORDNER).join(DATEI)).unwrap();
        assert!(wiederherstellen(daten, DATEI, 2).unwrap());
        assert_eq!(notizen(&daten.join(DATEI)), ["alt"]);
        assert_eq!(notizen(&daten.join("test-vor-wiederherstellung.db")), ["alt", "spaeter"]);
        assert!(!daten.join(WIEDERHERSTELLEN_ORDNER).join(DATEI).exists(), "nur einmal einsetzen");
        // danach normal nutzbar
        notiz(&db(daten), "neu");
        assert_eq!(notizen(&daten.join(DATEI)), ["alt", "neu"]);
    }

    #[test]
    fn lehnt_falsche_dateien_ab() {
        let dir = tempfile::tempdir().unwrap();
        let daten = dir.path();
        ordner_anlegen(daten).unwrap();
        let db = db(daten);
        notiz(&db, "bleibt");
        let ablage = daten.join(WIEDERHERSTELLEN_ORDNER);

        fs::write(ablage.join("anderer-name.db"), b"x").unwrap();
        assert!(wiederherstellen(daten, DATEI, 2).unwrap_err().contains("anderer-name.db"));
        fs::remove_file(ablage.join("anderer-name.db")).unwrap();

        fs::write(ablage.join(DATEI), b"keine datenbank").unwrap();
        assert!(wiederherstellen(daten, DATEI, 2).unwrap_err().contains("abgebrochen"));

        // Sicherung einer neueren App-Version
        db.mit(|c| Ok(sichern(c, daten, DATEI))).unwrap().unwrap();
        fs::copy(sicherungsdatei(daten, DATEI), ablage.join(DATEI)).unwrap();
        assert!(wiederherstellen(daten, DATEI, 1).unwrap_err().contains("neuer"));

        drop(db);
        assert_eq!(notizen(&daten.join(DATEI)), ["bleibt"], "Datenbank unveraendert");
    }
}
