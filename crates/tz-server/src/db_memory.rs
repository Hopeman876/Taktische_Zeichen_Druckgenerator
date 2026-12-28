//! Datenbank-Zugriffe fuer Online-Memory (Tabellen `memory_*`, Schema in `memory.rs`) und die
//! dauerhaft hinterlegten Bilder zu den Zeichen (`memory_bild`).
//!
//! Spielsitzung, Zeichen und Teilnehmer teilt sich das Spiel mit dem Online-Bingo (`bingo_*`).
//! Loeschen der Spielsitzung entfernt ueber `ON DELETE CASCADE` auch ihre Runde; die hinterlegten
//! Bilder gehoeren zu keiner Sitzung und bleiben.

use std::collections::HashMap;

use rusqlite::{params, OptionalExtension};

use crate::db::{Db, DbErgebnis};
use crate::partie::Partie;

/// Einstellungen einer Spielsitzung und Stand ueber alle Runden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryEinstellungen {
    pub teams: [String; 2],
    /// Paare je Runde (Vorgabe fuer die naechste Runde).
    pub paare: usize,
    /// So lange bleiben zwei nicht passende Karten offen.
    pub sekunden: u32,
    /// Hinterlegte Bilder statt der Namen zeigen.
    pub bilder: bool,
    /// Vorlage je Zeichen-Nummer (Pfad relativ zum Vorlagenordner), Schluessel der Bilder.
    pub vorlagen: Vec<String>,
    /// Zeichen-Nummern, die in frueheren Runden schon dran waren.
    pub benutzt: Vec<usize>,
    /// Gewonnene Runden je Partei.
    pub siege: HashMap<i64, usize>,
    /// Partei, die die letzte Runde begonnen hat.
    pub beginner: Option<i64>,
}

/// Aktuelle Runde einer Sitzung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryRunde {
    pub nr: i64,
    pub partie: Partie,
}

/// Hinterlegtes Bild ohne Inhalt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BildInfo {
    pub vorlage: String,
    /// Unix-Millisekunden.
    pub geaendert: i64,
}

fn json<T: serde::Serialize>(wert: &T) -> DbErgebnis<String> {
    serde_json::to_string(wert).map_err(crate::db::fehler)
}

fn aus_json<T: serde::de::DeserializeOwned + Default>(text: &str) -> T {
    serde_json::from_str(text).unwrap_or_default()
}

/// Beschaedigte Runde: als Datenbankfehler melden statt eine leere Runde zu zeigen.
fn partie_aus(text: &str) -> rusqlite::Result<Partie> {
    serde_json::from_str(text)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))
}

/// Zugriffe fuer Memory als Erweiterung der gemeinsamen Datenbank.
pub trait MemoryDb {
    fn db(&self) -> &Db;

    /// Legt die Einstellungen an oder ueberschreibt sie.
    fn memory_einstellungen_speichern(&self, sitzung: &str, e: &MemoryEinstellungen) -> DbErgebnis<()> {
        let (vorlagen, benutzt, siege) = (json(&e.vorlagen)?, json(&e.benutzt)?, json(&e.siege)?);
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO memory_sitzung
                    (sitzung_id, team1, team2, paare, sekunden, bilder, vorlagen, benutzt, siege, beginner)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(sitzung_id) DO UPDATE SET team1 = excluded.team1, team2 = excluded.team2,
                    paare = excluded.paare, sekunden = excluded.sekunden, bilder = excluded.bilder,
                    vorlagen = excluded.vorlagen, benutzt = excluded.benutzt, siege = excluded.siege,
                    beginner = excluded.beginner",
                params![
                    sitzung,
                    e.teams[0],
                    e.teams[1],
                    e.paare as i64,
                    e.sekunden,
                    e.bilder,
                    vorlagen,
                    benutzt,
                    siege,
                    e.beginner
                ],
            )
            .map(|_| ())
        })
    }

    fn memory_einstellungen(&self, sitzung: &str) -> DbErgebnis<Option<MemoryEinstellungen>> {
        self.db().mit(|c| {
            c.query_row(
                "SELECT team1, team2, paare, sekunden, bilder, vorlagen, benutzt, siege, beginner
                 FROM memory_sitzung WHERE sitzung_id = ?1",
                [sitzung],
                |r| {
                    Ok(MemoryEinstellungen {
                        teams: [r.get(0)?, r.get(1)?],
                        paare: usize::try_from(r.get::<_, i64>(2)?).unwrap_or(0),
                        sekunden: r.get(3)?,
                        bilder: r.get(4)?,
                        vorlagen: aus_json(&r.get::<_, String>(5)?),
                        benutzt: aus_json(&r.get::<_, String>(6)?),
                        siege: aus_json(&r.get::<_, String>(7)?),
                        beginner: r.get(8)?,
                    })
                },
            )
            .optional()
        })
    }

    fn memory_runde(&self, sitzung: &str) -> DbErgebnis<Option<MemoryRunde>> {
        self.db().mit(|c| {
            c.query_row("SELECT nr, partie FROM memory_runde WHERE sitzung_id = ?1", [sitzung], |r| {
                Ok(MemoryRunde { nr: r.get(0)?, partie: partie_aus(&r.get::<_, String>(1)?)? })
            })
            .optional()
        })
    }

    /// Neue Runde (ersetzt die vorherige). Die Bilder der Runde werden aus den hinterlegten
    /// kopiert: Aendert jemand waehrenddessen ein Bild, bleibt die laufende Runde unveraendert.
    /// `bilder`: Zeichen-Nummer und Vorlage der Zeichen, die ein Bild zeigen duerfen.
    fn memory_runde_anlegen(
        &self,
        sitzung: &str,
        runde: &MemoryRunde,
        bilder: &[(usize, &str)],
    ) -> DbErgebnis<()> {
        let partie = json(&runde.partie)?;
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            tx.execute("DELETE FROM memory_runde WHERE sitzung_id = ?1", [sitzung])?;
            tx.execute(
                "INSERT INTO memory_runde (sitzung_id, nr, laeuft, partie) VALUES (?1, ?2, ?3, ?4)",
                params![sitzung, runde.nr, runde.partie.laeuft, partie],
            )?;
            for (zeichen, vorlage) in bilder {
                tx.execute(
                    "INSERT INTO memory_rundenbild (sitzung_id, zeichen, bild)
                     SELECT ?1, ?2, klein FROM memory_bild WHERE vorlage = ?3",
                    params![sitzung, *zeichen as i64, vorlage],
                )?;
            }
            tx.commit()
        })
    }

    /// Aendert die aktuelle Runde in einem Schritt (zwei gleichzeitige Klicks nacheinander).
    /// Meldet `aendern` einen Fehler, bleibt die Runde, wie sie war. `None` = keine Runde.
    fn memory_runde_aendern<T>(
        &self,
        sitzung: &str,
        aendern: impl FnOnce(&mut Partie) -> Result<T, String>,
    ) -> DbErgebnis<Option<Result<(T, Partie), String>>>
    where
        Self: Sized,
    {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            let text: Option<String> = tx
                .query_row("SELECT partie FROM memory_runde WHERE sitzung_id = ?1", [sitzung], |r| r.get(0))
                .optional()?;
            let Some(text) = text else { return Ok(None) };
            let mut partie = partie_aus(&text)?;
            let wert = match aendern(&mut partie) {
                Ok(w) => w,
                Err(e) => return Ok(Some(Err(e))),
            };
            let neu = serde_json::to_string(&partie)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            tx.execute(
                "UPDATE memory_runde SET partie = ?2, laeuft = ?3 WHERE sitzung_id = ?1",
                params![sitzung, neu, partie.laeuft],
            )?;
            tx.commit()?;
            Ok(Some(Ok((wert, partie))))
        })
    }

    /// Bilder der aktuellen Runde (JPEG) je Zeichen-Nummer.
    fn memory_rundenbilder(&self, sitzung: &str) -> DbErgebnis<HashMap<usize, Vec<u8>>> {
        self.db().mit(|c| {
            let mut st = c.prepare("SELECT zeichen, bild FROM memory_rundenbild WHERE sitzung_id = ?1")?;
            let liste = st
                .query_map([sitzung], |r| {
                    Ok((usize::try_from(r.get::<_, i64>(0)?).unwrap_or(usize::MAX), r.get(1)?))
                })?
                .collect();
            liste
        })
    }

    /// Bild dauerhaft hinterlegen (ersetzt ein vorhandenes).
    fn paarbild_speichern(&self, vorlage: &str, gross: &[u8], klein: &[u8], jetzt: i64) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO memory_bild (vorlage, gross, klein, geaendert) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(vorlage) DO UPDATE SET gross = excluded.gross, klein = excluded.klein,
                    geaendert = excluded.geaendert",
                params![vorlage, gross, klein, jetzt],
            )
            .map(|_| ())
        })
    }

    fn paarbilder(&self) -> DbErgebnis<Vec<BildInfo>> {
        self.db().mit(|c| {
            let mut st = c.prepare("SELECT vorlage, geaendert FROM memory_bild ORDER BY vorlage")?;
            let liste =
                st.query_map([], |r| Ok(BildInfo { vorlage: r.get(0)?, geaendert: r.get(1)? }))?.collect();
            liste
        })
    }

    /// Bild (JPEG) in Spielgroesse.
    fn paarbild(&self, vorlage: &str) -> DbErgebnis<Option<Vec<u8>>> {
        self.db().mit(|c| {
            c.query_row("SELECT klein FROM memory_bild WHERE vorlage = ?1", [vorlage], |r| r.get(0))
                .optional()
        })
    }

    /// Bild (JPEG) in der aufbewahrten Groesse, fuer die Weitergabe in einer Set-Datei.
    fn paarbild_gross(&self, vorlage: &str) -> DbErgebnis<Option<Vec<u8>>> {
        self.db().mit(|c| {
            c.query_row("SELECT gross FROM memory_bild WHERE vorlage = ?1", [vorlage], |r| r.get(0))
                .optional()
        })
    }

    /// `false`, wenn kein Bild hinterlegt war.
    fn paarbild_entfernen(&self, vorlage: &str) -> DbErgebnis<bool> {
        self.db().mit(|c| c.execute("DELETE FROM memory_bild WHERE vorlage = ?1", [vorlage]).map(|n| n > 0))
    }
}

impl MemoryDb for Db {
    fn db(&self) -> &Db {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db_bingo::{BingoDb, Sitzung};
    use crate::partie::Partei;
    use tz_core::bingo::Zufall;

    fn db_mit_sitzung() -> (Db, MemoryEinstellungen) {
        let db = Db::im_speicher(crate::db_bingo::tests::MIGRATIONEN).unwrap();
        let s = Sitzung {
            id: "s1".into(),
            spielart: "memory".into(),
            modus: "einzeln".into(),
            bezeichnung: String::new(),
        };
        let zeichen: Vec<(String, String)> = (0..3).map(|i| (format!("Z{i}"), String::new())).collect();
        db.bingo_anlegen(&s, "ltok", "lh", "th", 100, &zeichen).unwrap();
        let e = MemoryEinstellungen {
            teams: ["A".into(), "B".into()],
            paare: 3,
            sekunden: 5,
            bilder: true,
            vorlagen: vec!["a.svg".into(), "b.svg".into(), "c.svg".into()],
            benutzt: vec![],
            siege: HashMap::new(),
            beginner: None,
        };
        db.memory_einstellungen_speichern("s1", &e).unwrap();
        (db, e)
    }

    #[test]
    fn runde_aendern_und_loeschen() {
        let (db, mut e) = db_mit_sitzung();
        e.siege.insert(-1, 2);
        e.beginner = Some(-1);
        db.memory_einstellungen_speichern("s1", &e).unwrap();
        assert_eq!(db.memory_einstellungen("s1").unwrap(), Some(e));

        db.paarbild_speichern("a.svg", b"gross", b"klein", 1).unwrap();
        let partie = Partie::neu(&[0, 1, 2], vec![Partei::neu(1, "Anna")], false, 0, &mut Zufall::new(1));
        let runde = MemoryRunde { nr: 1, partie };
        db.memory_runde_anlegen("s1", &runde, &[(0, "a.svg"), (1, "b.svg")]).unwrap();
        assert_eq!(db.memory_runde("s1").unwrap(), Some(runde.clone()));

        // Aendern des hinterlegten Bildes laesst die laufende Runde unveraendert
        db.paarbild_speichern("a.svg", b"neu", b"neu", 2).unwrap();
        assert_eq!(db.memory_rundenbilder("s1").unwrap(), HashMap::from([(0, b"klein".to_vec())]));

        let r = db
            .memory_runde_aendern("s1", |p| {
                p.zuege = 9;
                Err::<(), _>("nein".into())
            })
            .unwrap();
        assert_eq!(r, Some(Err("nein".into())));
        assert_eq!(db.memory_runde("s1").unwrap().unwrap().partie.zuege, 0, "bei Fehler unveraendert");
        db.memory_runde_aendern("s1", |p| {
            p.zuege = 9;
            Ok(())
        })
        .unwrap()
        .unwrap()
        .unwrap();
        assert_eq!(db.memory_runde("s1").unwrap().unwrap().partie.zuege, 9);
        assert_eq!(db.memory_runde_aendern("fehlt", |_| Ok(())).unwrap(), None);
        let liste = db.bingo_liste().unwrap();
        assert_eq!((liste[0].runden, liste[0].runde_laeuft), (1, true));

        db.memory_runde_anlegen("s1", &MemoryRunde { nr: 2, ..runde }, &[]).unwrap();
        assert!(db.memory_rundenbilder("s1").unwrap().is_empty(), "Bilder gehoeren zur Runde");
        db.bingo_loeschen("s1").unwrap();
        assert_eq!(db.memory_runde("s1").unwrap(), None);
        assert_eq!(db.memory_einstellungen("s1").unwrap(), None);
        assert_eq!(db.paarbilder().unwrap().len(), 1, "hinterlegte Bilder bleiben");
        assert_eq!(db.paarbild("a.svg").unwrap(), Some(b"neu".to_vec()));
        assert_eq!(db.paarbild_gross("a.svg").unwrap(), Some(b"neu".to_vec()));
        assert!(db.paarbild_entfernen("a.svg").unwrap());
        assert!(!db.paarbild_entfernen("a.svg").unwrap());
    }
}
