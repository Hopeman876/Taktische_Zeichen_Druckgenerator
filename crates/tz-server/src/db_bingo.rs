//! Datenbank-Zugriffe fuer Online-Bingo (Tabellen `bingo_*`, Schema 2 in `db.rs`).
//!
//! Tokens stehen nur als SHA-256-Hash in der Datenbank. Loeschen einer Spielsitzung entfernt
//! ueber `ON DELETE CASCADE` alle Zeichen, Teilnehmer, Runden, Karten und Meldungen.

use rusqlite::{params, OptionalExtension, Row};

use crate::db::{Db, DbErgebnis};

/// Eine Spielsitzung (ohne Tokens).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sitzung {
    pub id: String,
    /// `bingo`, `schiffe` oder `memory` (gemeinsame Sitzungstabelle aller Online-Spiele).
    pub spielart: String,
    pub modus: String,
    /// Frei waehlbare Bezeichnung fuer die Uebersicht (leer = keine).
    pub bezeichnung: String,
}

/// Zeile der Sitzungs-Uebersicht (ohne Tokens).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SitzungInfo {
    pub id: String,
    pub spielart: String,
    pub bezeichnung: String,
    pub modus: String,
    /// Unix-Sekunden.
    pub angelegt: i64,
    /// Letzte Aktivitaet (Unix-Sekunden).
    pub aktiv: i64,
    pub teilnehmer: usize,
    pub runden: usize,
    pub runde_laeuft: bool,
    /// Der Server kennt den Leitungslink: Die Uebersicht kann die Sitzung oeffnen.
    pub oeffnen: bool,
}

/// Ein Teilnehmer einer Spielsitzung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Teilnehmer {
    pub id: i64,
    pub name: String,
    /// Spielt mit (von der Leitung mit dem Start einer Runde aufgenommen).
    pub aktiv: bool,
    /// Ein anderes Geraet moechte diesen Namen uebernehmen (wartet auf die Leitung).
    pub uebernahme: bool,
    /// Schiffe versenken und Memory: Team 0 oder 1 (Bingo: immer 0).
    pub team: u8,
}

/// Eine Runde: Zugreihenfolge (Zeichen-Nummern der Sitzung), davon `gezogen` bereits gezogen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runde {
    pub id: i64,
    pub nr: i64,
    pub groesse: usize,
    pub joker: bool,
    pub reihenfolge: Vec<usize>,
    pub gezogen: usize,
    pub laeuft: bool,
}

impl Runde {
    /// Bereits gezogene Zeichen (in Zugreihenfolge).
    pub fn gezogene(&self) -> &[usize] {
        &self.reihenfolge[..self.gezogen.min(self.reihenfolge.len())]
    }
}

/// Karte eines Teilnehmers: Felder zeilenweise (`None` = Joker, sonst Zeichen-Nummer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Karte {
    pub teilnehmer_id: i64,
    pub felder: Vec<Option<usize>>,
    /// Vom Teilnehmer markierte Feld-Indizes.
    pub markiert: Vec<usize>,
}

/// „Bingo!“-Meldung eines Teilnehmers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meldung {
    pub id: i64,
    pub teilnehmer_id: i64,
    pub name: String,
    /// Anzahl gezogener Zeichen zum Zeitpunkt der Meldung.
    pub nach_ziehung: usize,
    pub gueltig: bool,
}

/// Wie ein Geraet zu einer Spielsitzung steht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Geraet {
    /// Gehoert zu diesem Teilnehmer.
    Teilnehmer(Teilnehmer),
    /// Moechte diesen Teilnehmer uebernehmen; die Leitung hat noch nicht entschieden.
    WartetAufUebernahme(Teilnehmer),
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

fn teilnehmer_aus(r: &Row) -> rusqlite::Result<Teilnehmer> {
    Ok(Teilnehmer {
        id: r.get(0)?,
        name: r.get(1)?,
        aktiv: r.get::<_, i64>(2)? != 0,
        uebernahme: r.get::<_, Option<String>>(3)?.is_some(),
        team: u8::from(r.get::<_, i64>(4)? != 0),
    })
}

const TEILNEHMER_SPALTEN: &str = "id, name, aktiv, uebernahme_hash, team";

fn runde_aus(r: &Row) -> rusqlite::Result<Runde> {
    Ok(Runde {
        id: r.get(0)?,
        nr: r.get(1)?,
        groesse: zahl(r.get(2)?),
        joker: r.get::<_, i64>(3)? != 0,
        reihenfolge: aus_json(&r.get::<_, String>(4)?),
        gezogen: zahl(r.get(5)?),
        laeuft: r.get::<_, i64>(6)? != 0,
    })
}

const RUNDE_SPALTEN: &str = "id, nr, groesse, joker, reihenfolge, gezogen, laeuft";

/// Online-Bingo-Zugriffe als Erweiterung der gemeinsamen Datenbank.
pub trait BingoDb {
    fn db(&self) -> &Db;

    /// Legt eine Spielsitzung mit ihren Zeichen (Name, Bild als Data-URL) an. Das Leitungs-Token
    /// wird mitgespeichert, damit die Uebersicht (mit Zugangscode) die Sitzung oeffnen kann.
    fn bingo_anlegen(
        &self,
        sitzung: &Sitzung,
        leitung: &str,
        leitung_hash: &str,
        teilnahme_hash: &str,
        jetzt: i64,
        zeichen: &[(String, String)],
    ) -> DbErgebnis<()> {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO bingo_sitzung
                    (id, leitung_hash, teilnahme_hash, modus, angelegt, aktiv, bezeichnung, leitung_token, spielart)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8)",
                params![
                    sitzung.id,
                    leitung_hash,
                    teilnahme_hash,
                    sitzung.modus,
                    jetzt,
                    sitzung.bezeichnung,
                    leitung,
                    sitzung.spielart
                ],
            )?;
            for (nr, (name, bild)) in zeichen.iter().enumerate() {
                tx.execute(
                    "INSERT INTO bingo_zeichen (sitzung_id, nr, name, bild) VALUES (?1, ?2, ?3, ?4)",
                    params![sitzung.id, nr as i64, name, bild],
                )?;
            }
            tx.commit()
        })
    }

    fn bingo_suche(&self, spalte: &str, hash: &str) -> DbErgebnis<Option<Sitzung>> {
        let sql = format!("SELECT id, modus, bezeichnung, spielart FROM bingo_sitzung WHERE {spalte} = ?1");
        self.db().mit(|c| {
            c.query_row(&sql, [hash], |r| {
                Ok(Sitzung { id: r.get(0)?, modus: r.get(1)?, bezeichnung: r.get(2)?, spielart: r.get(3)? })
            })
            .optional()
        })
    }

    fn bingo_per_leitung(&self, hash: &str) -> DbErgebnis<Option<Sitzung>> {
        self.bingo_suche("leitung_hash", hash)
    }

    fn bingo_per_teilnahme(&self, hash: &str) -> DbErgebnis<Option<Sitzung>> {
        self.bingo_suche("teilnahme_hash", hash)
    }

    /// Traegt das Leitungs-Token nach (Sitzungen von vor dem Speichern des Tokens), sobald die
    /// Leitung die Sitzung mit ihrem Link oeffnet.
    fn bingo_leitung_nachtragen(&self, id: &str, leitung: &str) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE bingo_sitzung SET leitung_token = ?2 WHERE id = ?1 AND leitung_token IS NULL",
                params![id, leitung],
            )
            .map(|_| ())
        })
    }

    /// Leitungs-Token einer Sitzung: `None`, wenn es die Sitzung nicht gibt, `Some(None)`, wenn
    /// der Server das Token (noch) nicht kennt.
    fn bingo_leitung_token(&self, id: &str) -> DbErgebnis<Option<Option<String>>> {
        self.db().mit(|c| {
            c.query_row("SELECT leitung_token FROM bingo_sitzung WHERE id = ?1", [id], |r| r.get(0))
                .optional()
        })
    }

    /// Merkt die letzte Aktivitaet (Grundlage fuer das Loeschen nach 7 Tagen).
    fn bingo_aktiv(&self, id: &str, jetzt: i64) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute("UPDATE bingo_sitzung SET aktiv = ?2 WHERE id = ?1", params![id, jetzt]).map(|_| ())
        })
    }

    fn bingo_modus(&self, id: &str, modus: &str) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute("UPDATE bingo_sitzung SET modus = ?2 WHERE id = ?1", params![id, modus]).map(|_| ())
        })
    }

    fn bingo_bezeichnung(&self, id: &str, bezeichnung: &str) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute("UPDATE bingo_sitzung SET bezeichnung = ?2 WHERE id = ?1", params![id, bezeichnung])
                .map(|_| ())
        })
    }

    /// Loescht eine Spielsitzung; `false`, wenn es sie nicht (mehr) gibt.
    fn bingo_loeschen(&self, id: &str) -> DbErgebnis<bool> {
        self.db().mit(|c| c.execute("DELETE FROM bingo_sitzung WHERE id = ?1", [id]).map(|n| n > 0))
    }

    /// Loescht Spielsitzungen ohne Aktivitaet seit `grenze`; liefert ihre Kennungen.
    fn bingo_aufraeumen(&self, grenze: i64) -> DbErgebnis<Vec<String>> {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            let ids = tx
                .prepare("SELECT id FROM bingo_sitzung WHERE aktiv < ?1")?
                .query_map([grenze], |r| r.get(0))?
                .collect::<rusqlite::Result<Vec<String>>>()?;
            tx.execute("DELETE FROM bingo_sitzung WHERE aktiv < ?1", [grenze])?;
            tx.commit()?;
            Ok(ids)
        })
    }

    /// Alle Spielsitzungen fuer die Uebersicht, zuletzt aktive zuerst.
    fn bingo_liste(&self) -> DbErgebnis<Vec<SitzungInfo>> {
        self.db().mit(|c| {
            c.prepare(
                "SELECT s.id, s.bezeichnung, s.modus, s.angelegt, s.aktiv,
                    (SELECT COUNT(*) FROM bingo_teilnehmer t WHERE t.sitzung_id = s.id),
                    (SELECT COALESCE(MAX(r.nr), 0) FROM bingo_runde r WHERE r.sitzung_id = s.id)
                        + (SELECT COALESCE(MAX(r.nr), 0) FROM schiffe_runde r WHERE r.sitzung_id = s.id)
                        + (SELECT COALESCE(MAX(r.nr), 0) FROM memory_runde r WHERE r.sitzung_id = s.id),
                    EXISTS (SELECT 1 FROM bingo_runde r WHERE r.sitzung_id = s.id AND r.laeuft = 1)
                        OR EXISTS (SELECT 1 FROM schiffe_runde r WHERE r.sitzung_id = s.id AND r.laeuft = 1)
                        OR EXISTS (SELECT 1 FROM memory_runde r WHERE r.sitzung_id = s.id AND r.laeuft = 1),
                    s.leitung_token IS NOT NULL, s.spielart
                 FROM bingo_sitzung s ORDER BY s.aktiv DESC, s.angelegt DESC",
            )?
            .query_map([], |r| {
                Ok(SitzungInfo {
                    id: r.get(0)?,
                    bezeichnung: r.get(1)?,
                    modus: r.get(2)?,
                    angelegt: r.get(3)?,
                    aktiv: r.get(4)?,
                    teilnehmer: zahl(r.get(5)?),
                    runden: zahl(r.get(6)?),
                    runde_laeuft: r.get::<_, i64>(7)? != 0,
                    oeffnen: r.get::<_, i64>(8)? != 0,
                    spielart: r.get(9)?,
                })
            })?
            .collect()
        })
    }

    /// Zeichen der Sitzung: (Nummer, Name, Bild als Data-URL).
    fn bingo_zeichen(&self, id: &str) -> DbErgebnis<Vec<(usize, String, String)>> {
        self.db().mit(|c| {
            let mut st =
                c.prepare("SELECT nr, name, bild FROM bingo_zeichen WHERE sitzung_id = ?1 ORDER BY nr")?;
            let liste = st.query_map([id], |r| Ok((zahl(r.get(0)?), r.get(1)?, r.get(2)?)))?.collect();
            liste
        })
    }

    /// Namen der Zeichen, Index = Nummer.
    fn bingo_zeichen_namen(&self, id: &str) -> DbErgebnis<Vec<String>> {
        self.db().mit(|c| {
            let mut st = c.prepare("SELECT name FROM bingo_zeichen WHERE sitzung_id = ?1 ORDER BY nr")?;
            let liste = st.query_map([id], |r| r.get(0))?.collect();
            liste
        })
    }

    fn teilnehmer_liste(&self, sitzung: &str) -> DbErgebnis<Vec<Teilnehmer>> {
        let sql =
            format!("SELECT {TEILNEHMER_SPALTEN} FROM bingo_teilnehmer WHERE sitzung_id = ?1 ORDER BY id");
        self.db().mit(|c| {
            let mut st = c.prepare(&sql)?;
            let liste = st.query_map([sitzung], teilnehmer_aus)?.collect();
            liste
        })
    }

    /// Teilnehmer mit diesem Namen (Gross-/Kleinschreibung egal) und ob er schon ein Geraet hat.
    fn teilnehmer_per_name(&self, sitzung: &str, name: &str) -> DbErgebnis<Option<Teilnehmer>> {
        let sql =
            format!("SELECT {TEILNEHMER_SPALTEN} FROM bingo_teilnehmer WHERE sitzung_id = ?1 AND name = ?2");
        self.db().mit(|c| c.query_row(&sql, params![sitzung, name], teilnehmer_aus).optional())
    }

    fn teilnehmer_anlegen(
        &self,
        sitzung: &str,
        name: &str,
        geraet_hash: &str,
        jetzt: i64,
    ) -> DbErgebnis<i64> {
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO bingo_teilnehmer (sitzung_id, name, geraet_hash, angelegt) VALUES (?1, ?2, ?3, ?4)",
                params![sitzung, name, geraet_hash, jetzt],
            )?;
            Ok(c.last_insert_rowid())
        })
    }

    /// Ein neues Geraet moechte den Teilnehmer uebernehmen (ersetzt eine fruehere Anfrage).
    fn uebernahme_anfragen(&self, teilnehmer: i64, hash: &str) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE bingo_teilnehmer SET uebernahme_hash = ?2 WHERE id = ?1",
                params![teilnehmer, hash],
            )
            .map(|_| ())
        })
    }

    /// Entscheidung der Leitung ueber eine Uebernahme. Erlaubt: das alte Geraet verliert den Zugang.
    fn uebernahme_entscheiden(&self, sitzung: &str, teilnehmer: i64, erlauben: bool) -> DbErgebnis<bool> {
        let sql = if erlauben {
            "UPDATE bingo_teilnehmer SET geraet_hash = uebernahme_hash, uebernahme_hash = NULL
             WHERE id = ?1 AND sitzung_id = ?2 AND uebernahme_hash IS NOT NULL"
        } else {
            "UPDATE bingo_teilnehmer SET uebernahme_hash = NULL WHERE id = ?1 AND sitzung_id = ?2"
        };
        self.db().mit(|c| c.execute(sql, params![teilnehmer, sitzung]).map(|n| n > 0))
    }

    /// Zu welchem Teilnehmer der Sitzung gehoert das Geraet?
    fn geraet(&self, sitzung: &str, hash: &str) -> DbErgebnis<Option<Geraet>> {
        let sql = format!(
            "SELECT {TEILNEHMER_SPALTEN}, geraet_hash = ?2 FROM bingo_teilnehmer
             WHERE sitzung_id = ?1 AND (geraet_hash = ?2 OR uebernahme_hash = ?2)"
        );
        self.db().mit(|c| {
            c.query_row(&sql, params![sitzung, hash], |r| {
                let t = teilnehmer_aus(r)?;
                Ok(if r.get::<_, Option<bool>>(5)?.unwrap_or(false) {
                    Geraet::Teilnehmer(t)
                } else {
                    Geraet::WartetAufUebernahme(t)
                })
            })
            .optional()
        })
    }

    fn teilnehmer_entfernen(&self, sitzung: &str, teilnehmer: i64) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute(
                "DELETE FROM bingo_teilnehmer WHERE id = ?1 AND sitzung_id = ?2",
                params![teilnehmer, sitzung],
            )
            .map(|n| n > 0)
        })
    }

    fn runde_aktuell(&self, sitzung: &str) -> DbErgebnis<Option<Runde>> {
        let sql =
            format!("SELECT {RUNDE_SPALTEN} FROM bingo_runde WHERE sitzung_id = ?1 ORDER BY nr DESC LIMIT 1");
        self.db().mit(|c| c.query_row(&sql, [sitzung], runde_aus).optional())
    }

    /// Neue Runde: alle wartenden Teilnehmer werden aufgenommen, jede Karte gehoert zu einem
    /// Teilnehmer. Fruehere Runden der Sitzung werden geloescht (nur die aktuelle zaehlt).
    fn runde_anlegen(
        &self,
        sitzung: &str,
        runde: &Runde,
        karten: &[(i64, Vec<Option<usize>>)],
    ) -> DbErgebnis<i64> {
        self.db().mit(|c| {
            let tx = c.unchecked_transaction()?;
            tx.execute("DELETE FROM bingo_runde WHERE sitzung_id = ?1", [sitzung])?;
            tx.execute(
                "INSERT INTO bingo_runde (sitzung_id, nr, groesse, joker, reihenfolge, gezogen, laeuft)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, 1)",
                params![sitzung, runde.nr, runde.groesse as i64, runde.joker, json(&runde.reihenfolge)],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute("UPDATE bingo_teilnehmer SET aktiv = 1 WHERE sitzung_id = ?1", [sitzung])?;
            for (teilnehmer, felder) in karten {
                tx.execute(
                    "INSERT INTO bingo_karte (runde_id, teilnehmer_id, felder) VALUES (?1, ?2, ?3)",
                    params![id, teilnehmer, json(felder)],
                )?;
            }
            tx.commit()?;
            Ok(id)
        })
    }

    /// Zieht das naechste Zeichen; `false`, wenn alle gezogen sind oder die Runde nicht laeuft.
    fn runde_ziehen(&self, runde: &Runde) -> DbErgebnis<bool> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE bingo_runde SET gezogen = gezogen + 1 WHERE id = ?1 AND laeuft = 1 AND gezogen < ?2",
                params![runde.id, runde.reihenfolge.len() as i64],
            )
            .map(|n| n > 0)
        })
    }

    fn runde_beenden(&self, runde: i64) -> DbErgebnis<()> {
        self.db().mit(|c| c.execute("UPDATE bingo_runde SET laeuft = 0 WHERE id = ?1", [runde]).map(|_| ()))
    }

    fn karten_abfrage(&self, sql: &str, p: impl rusqlite::Params) -> DbErgebnis<Vec<Karte>> {
        self.db().mit(|c| {
            let mut st = c.prepare(sql)?;
            let liste = st
                .query_map(p, |r| {
                    Ok(Karte {
                        teilnehmer_id: r.get(0)?,
                        felder: aus_json(&r.get::<_, String>(1)?),
                        markiert: aus_json(&r.get::<_, String>(2)?),
                    })
                })?
                .collect();
            liste
        })
    }

    fn karten(&self, runde: i64) -> DbErgebnis<Vec<Karte>> {
        self.karten_abfrage(
            "SELECT teilnehmer_id, felder, markiert FROM bingo_karte WHERE runde_id = ?1 ORDER BY teilnehmer_id",
            [runde],
        )
    }

    fn karte(&self, runde: i64, teilnehmer: i64) -> DbErgebnis<Option<Karte>> {
        self.karten_abfrage(
            "SELECT teilnehmer_id, felder, markiert FROM bingo_karte WHERE runde_id = ?1 AND teilnehmer_id = ?2",
            params![runde, teilnehmer],
        )
        .map(|mut k| k.pop())
    }

    fn karte_markieren(&self, runde: i64, teilnehmer: i64, markiert: &[usize]) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "UPDATE bingo_karte SET markiert = ?3 WHERE runde_id = ?1 AND teilnehmer_id = ?2",
                params![runde, teilnehmer, json(&markiert)],
            )
            .map(|_| ())
        })
    }

    fn meldung_anlegen(&self, runde: &Runde, teilnehmer: i64, gueltig: bool, jetzt: i64) -> DbErgebnis<()> {
        self.db().mit(|c| {
            c.execute(
                "INSERT INTO bingo_meldung (runde_id, teilnehmer_id, nach_ziehung, gueltig, zeitpunkt)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![runde.id, teilnehmer, runde.gezogen as i64, gueltig, jetzt],
            )
            .map(|_| ())
        })
    }

    fn meldungen(&self, runde: i64) -> DbErgebnis<Vec<Meldung>> {
        self.db().mit(|c| {
            let mut st = c.prepare(
                "SELECT m.teilnehmer_id, t.name, m.nach_ziehung, m.gueltig, m.id FROM bingo_meldung m
                 JOIN bingo_teilnehmer t ON t.id = m.teilnehmer_id WHERE m.runde_id = ?1 ORDER BY m.id",
            )?;
            let liste = st
                .query_map([runde], |r| {
                    Ok(Meldung {
                        teilnehmer_id: r.get(0)?,
                        name: r.get(1)?,
                        nach_ziehung: zahl(r.get(2)?),
                        gueltig: r.get::<_, i64>(3)? != 0,
                        id: r.get(4)?,
                    })
                })?
                .collect();
            liste
        })
    }
}

impl BingoDb for Db {
    fn db(&self) -> &Db {
        self
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::bingo::{BEZEICHNUNG_SCHEMA, LEITUNG_SCHEMA, SCHEMA, SPIELART_SCHEMA};
    use crate::db::SITZUNG_SCHEMA;

    pub(crate) const MIGRATIONEN: &[&str] = &[
        SITZUNG_SCHEMA,
        SCHEMA,
        SPIELART_SCHEMA,
        BEZEICHNUNG_SCHEMA,
        LEITUNG_SCHEMA,
        crate::schiffe::SCHEMA,
        crate::schiffe::SCHUETZE_SCHEMA,
        crate::memory::SCHEMA,
    ];

    fn sitzung(db: &Db) -> Sitzung {
        let s = Sitzung {
            id: "s1".into(),
            spielart: "bingo".into(),
            modus: "vor_ort".into(),
            bezeichnung: "Abend".into(),
        };
        let zeichen = vec![("A".to_string(), "data:a".to_string()), ("B".to_string(), "data:b".to_string())];
        db.bingo_anlegen(&s, "ltok", "lh", "th", 100, &zeichen).unwrap();
        s
    }

    #[test]
    fn sitzung_teilnehmer_und_runde() {
        let db = Db::im_speicher(MIGRATIONEN).unwrap();
        let s = sitzung(&db);
        assert_eq!(db.bingo_per_leitung("lh").unwrap(), Some(s.clone()));
        assert_eq!(db.bingo_per_teilnahme("th").unwrap(), Some(s.clone()));
        assert_eq!(db.bingo_per_teilnahme("lh").unwrap(), None, "Tokens nicht vertauschbar");
        assert_eq!(db.bingo_zeichen_namen("s1").unwrap(), vec!["A", "B"]);

        let anna = db.teilnehmer_anlegen("s1", "Anna", "g1", 100).unwrap();
        assert!(db.teilnehmer_anlegen("s1", "anna", "g2", 100).is_err(), "Name eindeutig (ohne Gross/klein)");
        assert_eq!(db.teilnehmer_per_name("s1", "ANNA").unwrap().map(|t| t.id), Some(anna));
        assert!(matches!(db.geraet("s1", "g1").unwrap(), Some(Geraet::Teilnehmer(t)) if !t.aktiv));

        // Uebernahme durch ein anderes Geraet erst nach Zustimmung
        db.uebernahme_anfragen(anna, "g2").unwrap();
        assert!(matches!(db.geraet("s1", "g2").unwrap(), Some(Geraet::WartetAufUebernahme(_))));
        assert!(db.uebernahme_entscheiden("s1", anna, true).unwrap());
        assert!(matches!(db.geraet("s1", "g2").unwrap(), Some(Geraet::Teilnehmer(_))));
        assert_eq!(db.geraet("s1", "g1").unwrap(), None, "altes Geraet verliert den Zugang");

        let r = Runde {
            id: 0,
            nr: 1,
            groesse: 1,
            joker: false,
            reihenfolge: vec![1, 0],
            gezogen: 0,
            laeuft: true,
        };
        db.runde_anlegen("s1", &r, &[(anna, vec![Some(1)])]).unwrap();
        let r = db.runde_aktuell("s1").unwrap().unwrap();
        assert!(db.teilnehmer_liste("s1").unwrap()[0].aktiv);
        assert!(db.runde_ziehen(&r).unwrap());
        let r = db.runde_aktuell("s1").unwrap().unwrap();
        assert_eq!(r.gezogene(), &[1]);
        db.karte_markieren(r.id, anna, &[0]).unwrap();
        assert_eq!(db.karte(r.id, anna).unwrap().unwrap().markiert, vec![0]);
        db.meldung_anlegen(&r, anna, true, 100).unwrap();
        assert_eq!(db.meldungen(r.id).unwrap()[0].name, "Anna");

        let liste = db.bingo_liste().unwrap();
        assert_eq!(liste.len(), 1);
        assert_eq!(liste[0].bezeichnung, "Abend");
        assert_eq!((liste[0].teilnehmer, liste[0].runden, liste[0].runde_laeuft), (1, 1, true));
        assert!(liste[0].oeffnen);
        assert_eq!(db.bingo_leitung_token("s1").unwrap(), Some(Some("ltok".into())));
        assert_eq!(db.bingo_leitung_token("gibt-es-nicht").unwrap(), None);
        db.bingo_bezeichnung("s1", "Neu").unwrap();
        assert_eq!(db.bingo_per_leitung("lh").unwrap().unwrap().bezeichnung, "Neu");

        assert!(db.bingo_loeschen("s1").unwrap());
        assert!(!db.bingo_loeschen("s1").unwrap(), "zweites Loeschen findet nichts");
        assert_eq!(db.bingo_liste().unwrap(), vec![]);
        assert_eq!(db.teilnehmer_liste("s1").unwrap(), vec![], "Loeschen entfernt alles");
        assert_eq!(db.karten(r.id).unwrap(), vec![]);
    }

    #[test]
    fn leitung_token_wird_nachgetragen() {
        let db = Db::im_speicher(MIGRATIONEN).unwrap();
        sitzung(&db);
        // Sitzung von vor dem Speichern des Tokens
        db.db().mit(|c| c.execute("UPDATE bingo_sitzung SET leitung_token = NULL", [])).unwrap();
        assert!(!db.bingo_liste().unwrap()[0].oeffnen);
        assert_eq!(db.bingo_leitung_token("s1").unwrap(), Some(None));
        db.bingo_leitung_nachtragen("s1", "ltok").unwrap();
        db.bingo_leitung_nachtragen("s1", "anderes").unwrap();
        assert_eq!(db.bingo_leitung_token("s1").unwrap(), Some(Some("ltok".into())), "nur einmal nachtragen");
        assert!(db.bingo_liste().unwrap()[0].oeffnen);
    }

    #[test]
    fn inaktive_sitzungen_werden_geloescht() {
        let db = Db::im_speicher(MIGRATIONEN).unwrap();
        sitzung(&db);
        assert!(db.bingo_aufraeumen(100).unwrap().is_empty());
        db.bingo_aktiv("s1", 50).unwrap();
        assert_eq!(db.bingo_aufraeumen(100).unwrap(), vec!["s1".to_string()]);
        assert_eq!(db.bingo_liste().unwrap(), vec![]);
    }
}
