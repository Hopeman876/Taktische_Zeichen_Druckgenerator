//! Benannte Zeichen-Sets (z. B. „Grundausbildung“) zum Wiederverwenden in allen Spielen.
//!
//! Gespeichert werden Pfade **relativ** zum Vorlagenordner und die (korrigierten) Namen auf den
//! Karten. Fehlt eine Datei beim Laden, wird sie gemeldet und uebersprungen.
//!
//! Die Server legen Sets in ihrer Datenbank ab (`tz-server`, `sets.rs`), die PC-App in der Datei
//! [`SETS_DATEI`] neben den Einstellungen ([`Setdatei`]).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tz_core::katalog::VorlageRef;
use tz_core::spiel::SpielZeichen;

use crate::pfade::{vorlage_im_katalog, vorlage_relativ};
use crate::{fehler, BefehlErgebnis};

/// Sets der PC-App im Datenordner.
pub const SETS_DATEI: &str = "sets.json";
/// Laengster Name eines Sets (Zeichen).
pub const MAX_NAME: usize = 60;
/// Hoechstens so viele Zeichen je Set (wie beim Anlegen einer Spielsitzung).
pub const MAX_ZEICHEN: usize = 500;

pub const SET_FEHLT: &str = "Dieses Set gibt es nicht (mehr).";
pub const NAME_VERGEBEN: &str = "Ein Set mit diesem Namen gibt es schon.";

/// Ein Zeichen im Set, wie es gespeichert wird.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Eintrag {
    /// Pfad relativ zum Vorlagenordner, mit `/` getrennt.
    pub pfad: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize)]
pub struct SetZeile {
    pub id: i64,
    pub name: String,
    pub anzahl: usize,
    /// Unix-Sekunden.
    pub geaendert: i64,
}

#[derive(Serialize)]
pub struct SetInhalt {
    pub id: i64,
    pub name: String,
    pub zeichen: Vec<SpielZeichen>,
    /// Vorlagen, die es nicht mehr gibt (relative Pfade).
    pub fehlend: Vec<String>,
}

/// Antwort auf Speichern und Umbenennen.
#[derive(Serialize)]
pub struct SetName {
    pub id: i64,
    pub name: String,
}

pub fn name_pruefen(name: &str) -> BefehlErgebnis<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.chars().count() {
        0 => Err("Bitte einen Namen für das Set eingeben.".into()),
        n if n > MAX_NAME => Err(format!("Der Name darf höchstens {MAX_NAME} Zeichen lang sein.")),
        _ if name.chars().any(char::is_control) => Err("Der Name enthält unzulässige Zeichen.".into()),
        _ => Ok(name),
    }
}

/// Auswahl der Oberflaeche in die gespeicherte Form bringen.
pub fn eintraege_aus(vorlagen: &Path, zeichen: &[SpielZeichen]) -> BefehlErgebnis<Vec<Eintrag>> {
    if zeichen.is_empty() {
        return Err("Ein Set braucht mindestens ein Zeichen.".into());
    }
    if zeichen.len() > MAX_ZEICHEN {
        return Err(format!(
            "Ein Set fasst höchstens {MAX_ZEICHEN} Zeichen, hier sind es {}.",
            zeichen.len()
        ));
    }
    zeichen
        .iter()
        .map(|s| match &s.vorlage {
            VorlageRef::Datei { pfad } => Ok(Eintrag {
                pfad: vorlage_relativ(vorlagen, pfad)?,
                name: s.name.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(String::from),
            }),
            VorlageRef::Blanko { .. } => Err("Blanko-Vorlagen lassen sich nicht speichern.".into()),
        })
        .collect()
}

/// Gespeicherte Eintraege mit aufgeloesten Pfaden.
pub fn inhalt(vorlagen: &Path, id: i64, name: String, eintraege: Vec<Eintrag>) -> SetInhalt {
    let mut zeichen = Vec::new();
    let mut fehlend = Vec::new();
    for e in eintraege {
        match vorlage_im_katalog(vorlagen, &e.pfad) {
            Some(pfad) => zeichen.push(SpielZeichen { vorlage: VorlageRef::Datei { pfad }, name: e.name }),
            None => fehlend.push(e.pfad),
        }
    }
    SetInhalt { id, name, zeichen, fehlend }
}

#[derive(Serialize, Deserialize, Clone)]
struct Gespeichertes {
    id: i64,
    name: String,
    geaendert: i64,
    zeichen: Vec<Eintrag>,
}

#[derive(Serialize, Deserialize, Default)]
struct Inhalt {
    sets: Vec<Gespeichertes>,
}

/// Ablage der PC-App: alle Sets in einer JSON-Datei.
pub struct Setdatei {
    pub pfad: PathBuf,
}

fn gleicher_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn jetzt() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

impl Setdatei {
    /// Eine unlesbare Datei ist ein Fehler, sonst gingen ihre Sets beim naechsten Speichern verloren.
    fn lesen(&self) -> BefehlErgebnis<Inhalt> {
        match std::fs::read_to_string(&self.pfad) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| fehler(format!("Sets nicht lesbar ({}): {e}", self.pfad.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Inhalt::default()),
            Err(e) => Err(fehler(format!("{}: {e}", self.pfad.display()))),
        }
    }

    fn schreiben(&self, inhalt: &Inhalt) -> BefehlErgebnis<()> {
        if let Some(ordner) = self.pfad.parent() {
            std::fs::create_dir_all(ordner).map_err(fehler)?;
        }
        // Erst daneben schreiben, dann umbenennen: nie eine halbe Datei
        let halb = self.pfad.with_extension("json.neu");
        std::fs::write(&halb, serde_json::to_string_pretty(inhalt).map_err(fehler)?).map_err(fehler)?;
        std::fs::rename(&halb, &self.pfad).map_err(fehler)
    }

    /// Alle Sets nach Namen.
    pub fn liste(&self) -> BefehlErgebnis<Vec<SetZeile>> {
        let mut sets = self.lesen()?.sets;
        sets.sort_by_key(|s| s.name.to_lowercase());
        Ok(sets
            .into_iter()
            .map(|s| SetZeile { id: s.id, name: s.name, anzahl: s.zeichen.len(), geaendert: s.geaendert })
            .collect())
    }

    pub fn laden(&self, vorlagen: &Path, id: i64) -> BefehlErgebnis<SetInhalt> {
        let s = self.lesen()?.sets.into_iter().find(|s| s.id == id).ok_or(SET_FEHLT)?;
        Ok(inhalt(vorlagen, s.id, s.name, s.zeichen))
    }

    /// Speichert unter dem Namen; ein vorhandenes Set gleichen Namens wird ersetzt.
    pub fn speichern(
        &self,
        vorlagen: &Path,
        name: &str,
        zeichen: &[SpielZeichen],
    ) -> BefehlErgebnis<SetName> {
        let name = name_pruefen(name)?;
        let zeichen = eintraege_aus(vorlagen, zeichen)?;
        let mut alle = self.lesen()?;
        let id = match alle.sets.iter().position(|s| gleicher_name(&s.name, &name)) {
            Some(i) => alle.sets.remove(i).id,
            None => alle.sets.iter().map(|s| s.id).max().unwrap_or(0) + 1,
        };
        alle.sets.push(Gespeichertes { id, name: name.clone(), geaendert: jetzt(), zeichen });
        self.schreiben(&alle)?;
        Ok(SetName { id, name })
    }

    pub fn umbenennen(&self, id: i64, name: &str) -> BefehlErgebnis<SetName> {
        let name = name_pruefen(name)?;
        let mut alle = self.lesen()?;
        if alle.sets.iter().any(|s| s.id != id && gleicher_name(&s.name, &name)) {
            return Err(NAME_VERGEBEN.into());
        }
        let s = alle.sets.iter_mut().find(|s| s.id == id).ok_or(SET_FEHLT)?;
        s.name.clone_from(&name);
        s.geaendert = jetzt();
        self.schreiben(&alle)?;
        Ok(SetName { id, name })
    }

    pub fn loeschen(&self, id: i64) -> BefehlErgebnis<()> {
        let mut alle = self.lesen()?;
        alle.sets.retain(|s| s.id != id);
        self.schreiben(&alle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zeichen(pfad: PathBuf, name: Option<&str>) -> SpielZeichen {
        SpielZeichen { vorlage: VorlageRef::Datei { pfad }, name: name.map(String::from) }
    }

    #[test]
    fn setdatei_ablauf() {
        let dir = tempfile::tempdir().unwrap();
        let vorlagen = dir.path().join("vorlagen");
        std::fs::create_dir_all(vorlagen.join("THW")).unwrap();
        let (gkw, mtw) = (vorlagen.join("THW/GKW.svg"), vorlagen.join("THW/MTW.svg"));
        std::fs::write(&gkw, "x").unwrap();
        std::fs::write(&mtw, "x").unwrap();
        let sets = Setdatei { pfad: dir.path().join("daten").join(SETS_DATEI) };
        assert!(sets.liste().unwrap().is_empty(), "ohne Datei keine Sets");

        let a = sets
            .speichern(&vorlagen, " Grund  ausbildung ", &[zeichen(gkw.clone(), Some(" Kran "))])
            .unwrap();
        assert_eq!(a.name, "Grund ausbildung");
        let b = sets.speichern(&vorlagen, "Fahrzeuge", &[zeichen(gkw.clone(), None)]).unwrap();
        let zwei = [zeichen(gkw.clone(), Some("Kran")), zeichen(mtw.clone(), None)];
        assert_eq!(sets.speichern(&vorlagen, "GRUND AUSBILDUNG", &zwei).unwrap().id, a.id, "ersetzt");
        assert_eq!(sets.liste().unwrap().iter().map(|s| s.anzahl).collect::<Vec<_>>(), [1, 2]);

        assert_eq!(sets.umbenennen(b.id, "grund ausbildung").err().unwrap(), NAME_VERGEBEN);
        assert_eq!(sets.umbenennen(b.id, "FAHRZEUGE").unwrap().name, "FAHRZEUGE", "nur Schreibweise");

        std::fs::remove_file(&mtw).unwrap();
        let i = sets.laden(&vorlagen, a.id).unwrap();
        assert_eq!(i.zeichen, [zeichen(gkw, Some("Kran"))], "Pfad wie im Katalog");
        assert_eq!(i.fehlend, ["THW/MTW.svg"]);

        sets.loeschen(a.id).unwrap();
        assert_eq!(sets.laden(&vorlagen, a.id).err().unwrap(), SET_FEHLT);
        assert!(sets.speichern(&vorlagen, "x", &[]).is_err());
        assert!(sets.speichern(&vorlagen, "x", &[zeichen(dir.path().join("fremd.svg"), None)]).is_err());

        std::fs::write(&sets.pfad, "kaputt").unwrap();
        assert!(sets.speichern(&vorlagen, "x", &zwei[..1]).is_err());
        assert_eq!(std::fs::read_to_string(&sets.pfad).unwrap(), "kaputt", "nie ueberschreiben");
    }
}
