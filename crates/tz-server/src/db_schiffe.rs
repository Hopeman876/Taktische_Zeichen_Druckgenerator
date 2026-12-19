//! Datenbank-Zugriffe fuer Online-Schiffe-versenken (Tabellen `schiffe_*`, Schema in `schiffe.rs`).
//!
//! Spielsitzung, Zeichen und Teilnehmer teilt sich das Spiel mit dem Online-Bingo (`bingo_*`,
//! siehe `db_bingo.rs`); hier liegen nur Einstellungen, Runden und Schuesse. Loeschen der
//! Spielsitzung entfernt ueber `ON DELETE CASCADE` auch diese Tabellen.

use rusqlite::{params, OptionalExtension, Row};

use crate::db::{Db, DbErgebnis};

/// Einstellungen einer Spielsitzung und Stand ueber alle Runden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Einstellungen {
    pub teams: [String; 2],
    /// Treffer, mit denen ein Team die Runde gewinnt (gilt ab der naechsten Runde).
    pub ziel: usize,
    pub spalten: usize,
    pub zeilen: usize,
    /// Gewonnene Runden je Team.
    pub siege: [usize; 2],
    /// Zeichen-Nummern, die in frueheren Runden schon auf dem Blatt waren.
    pub benutzt: Vec<usize>,
    /// Team, das die naechste Runde beginnt (`None` = Zufall, z. B. in der ersten Runde).
    pub naechster: Option<u8>,
}

/// Eine Runde: ein gemeinsames Blatt fuer beide Teams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchiffeRunde {
    pub id: i64,
    pub nr: i64,
    pub spalten: usize,
    pub zeilen: usize,
    pub ziel: usize,
    /// Zeichen-Nummer je Feld, zeilenweise.
    pub felder: Vec<usize>,
    /// Team, das zuerst waehlt.
    pub beginner: u8,
    pub laeuft: bool,
    /// Gewinner, sobald ein Team das Ziel erreicht hat (oder nach dem letzten Feld mehr Treffer).
    pub sieger: Option<u8>,
}

/// Ein gewaehltes Feld: `treffer` ist `None`, solange die Leitung nicht entschieden hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schuss {
    pub id: i64,
    /// Team, das das Feld gewaehlt hat.
    pub team: u8,
    pub feld: usize,
    /// `true` = Treffer (das andere Team konnte das Zeichen nicht benennen), `false` = abgewehrt.
    pub treffer: Option<bool>,
    /// Name des Mitglieds, das gewaehlt hat (`None` = stellvertretend von der Leitung).
    pub von: Option<String>,
}

fn json<T: serde::Serialize>(wert: &T) -> String {
    serde_json::to_string(wert).unwrap_or_else(|_| "[]".into())
}

fn aus_json<T: serde::de::DeserializeOwned + Default>(text: &str) -> T {
    serde_json::from_str(text).unwrap_or_default()
}

fn zahl(wert: i64) -> usize {
    usize::try_from(wert).unwrap_or(0)
}

fn team(wert: i64) -> u8 {
    u8::from(wert != 0)
}

fn einstellungen_aus(r: &Row) -> rusqlite::Result<Einstellungen> {
    Ok(Einstellungen {
        teams: [r.get(0)?, r.get(1)?],
        ziel: zahl(r.get(2)?),
        spalten: zahl(r.get(3)?),
        zeilen: zahl(r.get(4)?),
        siege: [zahl(r.get(5)?), zahl(r.get(6)?)],
        benutzt: aus_json(&r.get::<_, String>(7)?),
        naechster: r.get::<_, Option<i64>>(8)?.map(team),
    })
}

fn runde_aus(r: &Row) -> rusqlite::Result<SchiffeRunde> {
    Ok(SchiffeRunde {
        id: r.get(0)?,
        nr: r.get(1)?,
        spalten: zahl(r.get(2)?),
        zeilen: zahl(r.get(3)?),
        ziel: zahl(r.get(4)?),
        felder: aus_json(&r.get::<_, String>(5)?),
        beginner: team(r.get(6)?),
        laeuft: r.get::<_, i64>(7)? != 0,
        sieger: r.get::<_, Option<i64>>(8)?.map(team),
    })
}

const RUNDE_SPALTEN: &str = "id, nr, spalten, zeilen, ziel, felder, beginner, laeuft, sieger";

/// Zugriffe fuer Schiffe versenken als Erweiterung der gemeinsamen Datenbank.
pub trait SchiffeDb {
    fn db(&self) -> &Db;

    fn schiffe_einstellungen_anlegen(&self, sitzung: &str, e: &Einstellungen) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO schiffe_sitzung
                    (sitzung_id, team1, team2, ziel, spalten, zeilen, siege1, siege2, benutzt, naechster)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    sitzung,
                    e.teams[0],
                    e.teams[1],
                    e.ziel as i64,
                    e.spalten as i64,
                    e.zeilen as i64,
                    e.siege[0] as i64,
                    e.siege[1] as i64,
                    json(&e.benutzt),
                    e.naechster.map(i64::from)
                ],
            )
            .map(|_| ())
        })
    }

    fn schiffe_einstellungen(&self, sitzung: &str) -> DbErgebnis<Option<Einstellungen>> {
        self.db().mit(|c| {
            c.query_row(
                "SELECT team1, team2, ziel, spalten, zeilen, siege1, siege2, benutzt, naechster
                 FROM schiffe_sitzung WHERE sitzung_id = ?1",
                [sitzung],
                einstellungen_aus,
            )
            .optional()
        })
    }

    fn schiffe_einstellungen_speichern(&self, sitzung: &str, e: &Einstellungen) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE schiffe_sitzung SET team1 = ?2, team2 = ?3, ziel = ?4, spalten = ?5, zeilen = ?6,
                    siege1 = ?7, siege2 = ?8, benutzt = ?9, naechster = ?10
                 WHERE sitzung_id = ?1",
                params![
                    sitzung,
                    e.teams[0],
                    e.teams[1],
                    e.ziel as i64,
                    e.spalten as i64,
                    e.zeilen as i64,
                    e.siege[0] as i64,
                    e.siege[1] as i64,
                    json(&e.benutzt),
                    e.naechster.map(i64::from)
                ],
            )
            .map(|_| ())
        })
    }

    fn schiffe_runde_aktuell(&self, sitzung: &str) -> DbErgebnis<Option<SchiffeRunde>> {
        let sql = format!(
            "SELECT {RUNDE_SPALTEN} FROM schiffe_runde WHERE sitzung_id = ?1 ORDER BY nr DESC LIMIT 1"
        );
        self.db().mit(|c| c.query_row(&sql, [sitzung], runde_aus).optional())
    }

    /// Neue Runde: Fruehere Runden samt Schuessen werden geloescht (die Historie gilt nur bis
    /// zur naechsten Runde).
    fn schiffe_runde_anlegen(&self, sitzung: &str, runde: &SchiffeRunde) -> DbErgebnis<i64> {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            tx.execute("DELETE FROM schiffe_runde WHERE sitzung_id = ?1", [sitzung])?;
            tx.execute(
                "INSERT INTO schiffe_runde (sitzung_id, nr, spalten, zeilen, ziel, felder, beginner, laeuft)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)",
                params![
                    sitzung,
                    runde.nr,
                    runde.spalten as i64,
                    runde.zeilen as i64,
                    runde.ziel as i64,
                    json(&runde.felder),
                    i64::from(runde.beginner)
                ],
            )?;
            let id = tx.last_insert_rowid();
            tx.commit()?;
            Ok(id)
        })
    }

    /// Schuesse der Runde in Reihenfolge.
    fn schiffe_schuesse(&self, runde: i64) -> DbErgebnis<Vec<Schuss>> {
        self.db().mit(|c| {
            let mut st = c.prepare(
                "SELECT id, team, feld, treffer, von FROM schiffe_schuss WHERE runde_id = ?1 ORDER BY id",
            )?;
            let liste = st
                .query_map([runde], |r| {
                    Ok(Schuss {
                        id: r.get(0)?,
                        team: team(r.get(1)?),
                        feld: zahl(r.get(2)?),
                        treffer: r.get::<_, Option<i64>>(3)?.map(|t| t != 0),
                        von: r.get(4)?,
                    })
                })?
                .collect();
            liste
        })
    }

    /// Feld waehlen. `false`, wenn die Runde nicht laeuft, noch ein Feld offen ist oder das Feld
    /// schon gewaehlt wurde (in einem Schritt, damit zwei gleichzeitige Klicks nicht beide zaehlen).
    fn schiffe_schiessen(&self, runde: i64, team: u8, feld: usize, von: Option<&str>) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO schiffe_schuss (runde_id, team, feld, von)
                 SELECT ?1, ?2, ?3, ?4
                 WHERE EXISTS (SELECT 1 FROM schiffe_runde WHERE id = ?1 AND laeuft = 1)
                   AND NOT EXISTS (SELECT 1 FROM schiffe_schuss WHERE runde_id = ?1 AND treffer IS NULL)
                 ON CONFLICT DO NOTHING",
                params![runde, i64::from(team), feld as i64, von],
            )
            .map(|n| n > 0)
        })
    }

    /// Entscheidung der Leitung ueber das offene Feld; `false`, wenn keines offen ist.
    fn schiffe_entscheiden(&self, runde: i64, treffer: bool) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE schiffe_schuss SET treffer = ?2 WHERE runde_id = ?1 AND treffer IS NULL",
                params![runde, treffer],
            )
            .map(|n| n > 0)
        })
    }

    /// Offenes Feld zuruecknehmen (z. B. verklickt); `false`, wenn keines offen ist.
    fn schiffe_zuruecknehmen(&self, runde: i64) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute("DELETE FROM schiffe_schuss WHERE runde_id = ?1 AND treffer IS NULL", [runde])
                .map(|n| n > 0)
        })
    }

    /// Entscheidung nachtraeglich aendern.
    fn schiffe_schuss_setzen(&self, schuss: i64, treffer: bool) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute("UPDATE schiffe_schuss SET treffer = ?2 WHERE id = ?1", params![schuss, treffer])
                .map(|_| ())
        })
    }

    /// Ergebnis der Runde und Stand der Sitzung (Siege, naechster Beginner) gemeinsam speichern.
    fn schiffe_runde_ergebnis(
        &self,
        sitzung: &str,
        runde: i64,
        laeuft: bool,
        sieger: Option<u8>,
        siege: [usize; 2],
        naechster: Option<u8>,
    ) -> DbErgebnis<()> {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            if !laeuft {
                tx.execute("DELETE FROM schiffe_schuss WHERE runde_id = ?1 AND treffer IS NULL", [runde])?;
            }
            tx.execute(
                "UPDATE schiffe_runde SET laeuft = ?2, sieger = ?3 WHERE id = ?1",
                params![runde, laeuft, sieger.map(i64::from)],
            )?;
            tx.execute(
                "UPDATE schiffe_sitzung SET siege1 = ?2, siege2 = ?3, naechster = ?4 WHERE sitzung_id = ?1",
                params![sitzung, siege[0] as i64, siege[1] as i64, naechster.map(i64::from)],
            )?;
            tx.commit()
        })
    }

    /// Teilnehmer einem Team zuordnen; `false`, wenn es ihn in der Sitzung nicht gibt.
    fn teilnehmer_team(&self, sitzung: &str, teilnehmer: i64, team: u8) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE bingo_teilnehmer SET team = ?3 WHERE id = ?1 AND sitzung_id = ?2",
                params![teilnehmer, sitzung, i64::from(team)],
            )
            .map(|n| n > 0)
        })
    }
}

impl SchiffeDb for Db {
    fn db(&self) -> &Db {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db_bingo::{BingoDb, Sitzung};

    fn db_mit_sitzung() -> Db {
        let db = Db::im_speicher(crate::db_bingo::tests::MIGRATIONEN).unwrap();
        let s = Sitzung {
            id: "s1".into(),
            spielart: "schiffe".into(),
            modus: String::new(),
            bezeichnung: "Abend".into(),
        };
        let zeichen: Vec<(String, String)> = (0..8).map(|i| (format!("Z{i}"), format!("data:{i}"))).collect();
        db.bingo_anlegen(&s, "ltok", "lh", "th", 100, &zeichen).unwrap();
        let e = Einstellungen {
            teams: ["Rot".into(), "Blau".into()],
            ziel: 2,
            spalten: 2,
            zeilen: 2,
            siege: [0, 0],
            benutzt: vec![],
            naechster: None,
        };
        db.schiffe_einstellungen_anlegen("s1", &e).unwrap();
        db
    }

    fn runde(nr: i64) -> SchiffeRunde {
        SchiffeRunde {
            id: 0,
            nr,
            spalten: 2,
            zeilen: 2,
            ziel: 2,
            felder: vec![3, 1, 0, 2],
            beginner: 1,
            laeuft: true,
            sieger: None,
        }
    }

    #[test]
    fn runde_und_schuesse() {
        let db = db_mit_sitzung();
        assert_eq!(db.bingo_per_leitung("lh").unwrap().unwrap().spielart, "schiffe");
        let mut e = db.schiffe_einstellungen("s1").unwrap().unwrap();
        assert_eq!(e.teams, ["Rot".to_string(), "Blau".to_string()]);
        e.benutzt = vec![1, 2];
        e.naechster = Some(1);
        db.schiffe_einstellungen_speichern("s1", &e).unwrap();
        assert_eq!(db.schiffe_einstellungen("s1").unwrap().unwrap(), e);

        let id = db.schiffe_runde_anlegen("s1", &runde(1)).unwrap();
        let r = db.schiffe_runde_aktuell("s1").unwrap().unwrap();
        assert_eq!((r.id, r.beginner, r.felder.clone(), r.laeuft), (id, 1, vec![3, 1, 0, 2], true));

        assert!(db.schiffe_schiessen(id, 1, 2, Some("Anna")).unwrap());
        assert!(!db.schiffe_schiessen(id, 0, 3, None).unwrap(), "erst entscheiden, dann weiter");
        assert!(db.schiffe_entscheiden(id, true).unwrap());
        assert!(!db.schiffe_entscheiden(id, false).unwrap(), "nichts mehr offen");
        assert!(!db.schiffe_schiessen(id, 0, 2, None).unwrap(), "Feld schon gewaehlt");
        assert!(db.schiffe_schiessen(id, 0, 0, None).unwrap());
        assert!(db.schiffe_zuruecknehmen(id).unwrap());
        assert_eq!(
            db.schiffe_schuesse(id).unwrap(),
            vec![Schuss { id: 1, team: 1, feld: 2, treffer: Some(true), von: Some("Anna".into()) }]
        );
        db.schiffe_schuss_setzen(1, false).unwrap();
        assert_eq!(db.schiffe_schuesse(id).unwrap()[0].treffer, Some(false));

        db.schiffe_runde_ergebnis("s1", id, false, Some(0), [1, 0], Some(1)).unwrap();
        assert!(!db.schiffe_schiessen(id, 0, 1, None).unwrap(), "Runde beendet");
        let r = db.schiffe_runde_aktuell("s1").unwrap().unwrap();
        assert_eq!((r.laeuft, r.sieger), (false, Some(0)));
        let e = db.schiffe_einstellungen("s1").unwrap().unwrap();
        assert_eq!((e.siege, e.naechster), ([1, 0], Some(1)));

        // Neue Runde: alte Runde und ihre Schuesse sind weg
        db.schiffe_runde_anlegen("s1", &runde(2)).unwrap();
        assert_eq!(db.schiffe_runde_aktuell("s1").unwrap().unwrap().nr, 2);
        assert_eq!(db.schiffe_schuesse(id).unwrap(), vec![]);
        let liste = db.bingo_liste().unwrap();
        assert_eq!(
            (liste[0].spielart.as_str(), liste[0].runden, liste[0].runde_laeuft),
            ("schiffe", 2, true)
        );
    }

    #[test]
    fn teams_und_loeschen() {
        let db = db_mit_sitzung();
        let anna = db.teilnehmer_anlegen("s1", "Anna", "g1", 100).unwrap();
        assert_eq!(db.teilnehmer_liste("s1").unwrap()[0].team, 0);
        assert!(db.teilnehmer_team("s1", anna, 1).unwrap());
        assert!(!db.teilnehmer_team("anders", anna, 0).unwrap(), "nur in der eigenen Sitzung");
        assert_eq!(db.teilnehmer_liste("s1").unwrap()[0].team, 1);

        let id = db.schiffe_runde_anlegen("s1", &runde(1)).unwrap();
        db.schiffe_schiessen(id, 1, 0, None).unwrap();
        assert!(db.bingo_loeschen("s1").unwrap());
        assert_eq!(db.schiffe_einstellungen("s1").unwrap(), None, "Loeschen entfernt alles");
        assert_eq!(db.schiffe_runde_aktuell("s1").unwrap(), None);
        assert_eq!(db.schiffe_schuesse(id).unwrap(), vec![]);
    }
}
