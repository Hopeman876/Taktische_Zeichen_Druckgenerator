//! Dauerhafte Ablage der Web-App fuer Projekte und Uebersichten: normale Dateien, wie sie auch die
//! PC-App speichert, je Art in einem Ordner unter `DATA_DIR`, ohne Datenbank. Dateien, die jemand
//! dort ablegt (z. B. ueber die File Station), erscheinen genauso in der Liste. Alle mit dem
//! Zugangscode sehen dieselben Dateien.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use serde_json::Value;

use tz_befehle::{fehler, BefehlErgebnis};

/// Laengster Name einer Datei ohne Endung (Zeichen).
const NAME_MAX: usize = 100;

/// Eine Art von Dateien; `K` ist, was ihre Liste aus jeder Datei braucht.
pub struct Ablage<K> {
    pub endung: &'static str,
    /// Bezeichnung in Meldungen, zugleich Dateiname, wenn vom gewuenschten Namen nichts uebrig bleibt.
    pub art: &'static str,
    /// Meldung fuer Dateien, die nicht dazugehoeren.
    pub falsche_datei: &'static str,
    /// Prueft eine Datei und liest den Kopf.
    pub kopf: fn(&Value) -> BefehlErgebnis<K>,
}

pub struct Eintrag<K> {
    pub datei: String,
    /// Dateiname ohne Endung.
    pub name: String,
    /// Zuletzt geaendert (Millisekunden seit 1970).
    pub geaendert: u64,
    pub kopf: K,
}

#[derive(Debug, Serialize)]
pub struct Gespeichert {
    pub datei: String,
    /// Name, unter dem die Datei in der Liste steht.
    pub name: String,
}

impl<K> Ablage<K> {
    fn lese(&self, pfad: &Path) -> BefehlErgebnis<Value> {
        let text = std::fs::read_to_string(pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
        // Windows-Programme schreiben manchmal eine Kennung (BOM) an den Dateianfang
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| self.falsche_datei.to_string())
    }

    /// Dateien dieser Art im Ordner (fehlt er, gibt es keine). Versteckte Dateien zaehlen nicht.
    fn dateien(&self, ordner: &Path) -> BefehlErgebnis<Vec<(String, PathBuf)>> {
        if !ordner.is_dir() {
            return Ok(Vec::new());
        }
        Ok(std::fs::read_dir(ordner)
            .map_err(fehler)?
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
            .filter(|(name, _)| name.ends_with(self.endung) && !name.starts_with('.'))
            .collect())
    }

    /// Alle Dateien, neueste zuerst. Unlesbare fehlen in der Liste und stehen im Log.
    pub fn liste(&self, ordner: &Path) -> BefehlErgebnis<Vec<Eintrag<K>>> {
        let mut liste = Vec::new();
        for (datei, pfad) in self.dateien(ordner)? {
            let kopf = match self.lese(&pfad).and_then(|s| (self.kopf)(&s)) {
                Ok(k) => k,
                Err(e) => {
                    log::warn!("{} {datei} uebersprungen: {e}", self.art);
                    continue;
                }
            };
            let geaendert = pfad
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
            liste.push(Eintrag { name: self.name(&datei), datei, geaendert, kopf });
        }
        liste.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then_with(|| a.name.cmp(&b.name)));
        Ok(liste)
    }

    /// Liest eine Datei. `datei` muss in der Liste stehen, Pfade sind damit ausgeschlossen.
    pub fn laden(&self, ordner: &Path, datei: &str) -> BefehlErgebnis<Value> {
        let (_, pfad) = self
            .dateien(ordner)?
            .into_iter()
            .find(|(name, _)| name == datei)
            .ok_or_else(|| format!("{} nicht gefunden: {datei}", self.art))?;
        let inhalt = self.lese(&pfad)?;
        (self.kopf)(&inhalt)?;
        Ok(inhalt)
    }

    fn name(&self, datei: &str) -> String {
        datei.strip_suffix(self.endung).unwrap_or(datei).to_string()
    }

    /// Name ohne Endung und ohne Zeichen, die auf Windows oder der NAS stoeren.
    fn sauberer_name(&self, name: &str) -> String {
        let name = name.trim();
        let name = name.strip_suffix(self.endung).unwrap_or(name);
        let sauber: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() || " -_.,()+&".contains(c) { c } else { '_' })
            .take(NAME_MAX)
            .collect();
        let sauber = sauber.trim_matches([' ', '.']);
        if sauber.is_empty() {
            self.art.into()
        } else {
            sauber.to_string()
        }
    }

    /// Speichert eine Datei. Gibt es den Namen schon und ist `ueberschreiben` nicht gesetzt, bekommt
    /// sie eine Nummer; liegt genau dieser Stand schon unter dem Namen, entsteht keine zweite Datei.
    pub fn speichern(
        &self,
        ordner: &Path,
        name: &str,
        inhalt: &Value,
        ueberschreiben: bool,
    ) -> BefehlErgebnis<Gespeichert> {
        (self.kopf)(inhalt)?;
        std::fs::create_dir_all(ordner).map_err(fehler)?;
        let basis = self.sauberer_name(name);
        let mut datei = format!("{basis}{}", self.endung);
        if !ueberschreiben {
            let mut nr = 2;
            while ordner.join(&datei).exists() {
                if self.lese(&ordner.join(&datei)).is_ok_and(|s| s == *inhalt) {
                    return Ok(Gespeichert { name: self.name(&datei), datei });
                }
                datei = format!("{basis}_{nr}{}", self.endung);
                nr += 1;
            }
        }
        let text = serde_json::to_string_pretty(inhalt).map_err(fehler)?;
        // Erst daneben schreiben, dann umbenennen: nie eine halbe Datei in der Liste
        let halb = ordner.join(format!(".{datei}.neu"));
        std::fs::write(&halb, text).map_err(fehler)?;
        std::fs::rename(&halb, ordner.join(&datei)).map_err(fehler)?;
        log::info!("{} gespeichert: {datei}", self.art);
        Ok(Gespeichert { name: self.name(&datei), datei })
    }
}
