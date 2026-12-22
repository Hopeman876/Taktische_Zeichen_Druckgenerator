//! Dauerhaft gespeicherte Projekte der Web-App: normale Projektdateien (`*.tzdg.json`) im Ordner
//! `DATA_DIR/projekte`, ohne Datenbank. Dateien, die jemand dort ablegt (z. B. ueber die File
//! Station), erscheinen genauso in der Liste. Alle mit dem Zugangscode sehen dieselben Projekte.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use tz_befehle::{fehler, BefehlErgebnis};
use tz_core::config::Layout;
use tz_core::katalog::VorlageRef;
use tz_core::uebersicht::Vorlagensuche;

/// Endung und Kennung der Projektdateien (wie beim Speichern in der PC-App).
const ENDUNG: &str = ".tzdg.json";
const FORMAT: &str = "tzdg-session";
/// Vorschaubilder je Projekt in der Liste.
const VORSCHAU_BILDER: usize = 3;
/// Laengster Name eines Projekts (Zeichen).
const NAME_MAX: usize = 100;
/// Name, wenn von der Eingabe kein erlaubtes Zeichen uebrig bleibt.
const NAME_ERSATZ: &str = "Projekt";
const KEIN_PROJEKT: &str = "Das ist keine Projektdatei des Druckgenerators";

/// Was die Liste aus einer Projektdatei braucht.
#[derive(Deserialize)]
struct Kopf {
    format: String,
    config: KopfConfig,
    posten: Vec<KopfPosten>,
}

#[derive(Deserialize)]
struct KopfConfig {
    layout: Layout,
}

#[derive(Deserialize)]
struct KopfPosten {
    name: String,
    #[serde(default)]
    kategorie: String,
    vorlage: VorlageRef,
}

/// Eintrag der Projektliste.
#[derive(Debug, Serialize)]
pub struct ProjektEintrag {
    pub datei: String,
    pub name: String,
    pub layout: Layout,
    /// Anzahl Positionen.
    pub anzahl: usize,
    /// Zuletzt geaendert (Millisekunden seit 1970).
    pub geaendert: u64,
    /// Gefundene Grafiken der ersten Zeichen.
    pub bilder: Vec<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct Gespeichert {
    pub datei: String,
}

fn lese(pfad: &Path) -> BefehlErgebnis<Value> {
    let text = std::fs::read_to_string(pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
    // Windows-Programme schreiben manchmal eine Kennung (BOM) an den Dateianfang
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| KEIN_PROJEKT.to_string())
}

fn kopf(session: &Value) -> BefehlErgebnis<Kopf> {
    let kopf: Kopf = Kopf::deserialize(session).map_err(|_| KEIN_PROJEKT.to_string())?;
    if kopf.format == FORMAT {
        Ok(kopf)
    } else {
        Err(KEIN_PROJEKT.into())
    }
}

/// Projektdateien im Ordner (fehlt er, gibt es keine). Versteckte Dateien zaehlen nicht.
fn dateien(ordner: &Path) -> BefehlErgebnis<Vec<(String, PathBuf)>> {
    if !ordner.is_dir() {
        return Ok(Vec::new());
    }
    Ok(std::fs::read_dir(ordner)
        .map_err(fehler)?
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
        .filter(|(name, _)| name.ends_with(ENDUNG) && !name.starts_with('.'))
        .collect())
}

/// Alle Projekte, neueste zuerst. Unlesbare Dateien fehlen in der Liste und stehen im Log.
pub fn liste(ordner: &Path, suche: &Vorlagensuche) -> BefehlErgebnis<Vec<ProjektEintrag>> {
    let mut liste = Vec::new();
    for (datei, pfad) in dateien(ordner)? {
        let kopf = match lese(&pfad).and_then(|s| kopf(&s)) {
            Ok(k) => k,
            Err(e) => {
                log::warn!("Projekt {datei} uebersprungen: {e}");
                continue;
            }
        };
        let geaendert = pfad
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let bilder = kopf
            .posten
            .iter()
            .filter_map(|p| match &p.vorlage {
                VorlageRef::Datei { pfad } => suche.finde(pfad, &p.kategorie, &p.name),
                VorlageRef::Blanko { .. } => None,
            })
            .take(VORSCHAU_BILDER)
            .collect();
        liste.push(ProjektEintrag {
            name: datei.trim_end_matches(ENDUNG).to_string(),
            datei,
            layout: kopf.config.layout,
            anzahl: kopf.posten.len(),
            geaendert,
            bilder,
        });
    }
    liste.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then_with(|| a.name.cmp(&b.name)));
    Ok(liste)
}

/// Liest ein Projekt. `datei` muss in der Liste stehen, Pfade sind damit ausgeschlossen.
pub fn laden(ordner: &Path, datei: &str) -> BefehlErgebnis<Value> {
    let (_, pfad) = dateien(ordner)?
        .into_iter()
        .find(|(name, _)| name == datei)
        .ok_or_else(|| format!("Projekt nicht gefunden: {datei}"))?;
    let session = lese(&pfad)?;
    kopf(&session)?;
    Ok(session)
}

/// Dateiname ohne Zeichen, die auf Windows oder der NAS stoeren.
fn dateiname(name: &str) -> String {
    let name = name.trim().trim_end_matches(".json").trim_end_matches(".tzdg");
    let sauber: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_.,()+&".contains(c) { c } else { '_' })
        .take(NAME_MAX)
        .collect();
    let sauber = sauber.trim_matches([' ', '.']);
    if sauber.is_empty() {
        NAME_ERSATZ.into()
    } else {
        sauber.to_string()
    }
}

/// Speichert ein Projekt. Gibt es den Namen schon und ist `ueberschreiben` nicht gesetzt, bekommt
/// die Datei eine Nummer; liegt genau dieser Stand schon unter dem Namen, entsteht keine zweite Datei.
pub fn speichern(
    ordner: &Path,
    name: &str,
    session: &Value,
    ueberschreiben: bool,
) -> BefehlErgebnis<Gespeichert> {
    kopf(session)?;
    std::fs::create_dir_all(ordner).map_err(fehler)?;
    let basis = dateiname(name);
    let mut datei = format!("{basis}{ENDUNG}");
    if !ueberschreiben {
        let mut nr = 2;
        while ordner.join(&datei).exists() {
            if lese(&ordner.join(&datei)).is_ok_and(|s| s == *session) {
                return Ok(Gespeichert { datei });
            }
            datei = format!("{basis}_{nr}{ENDUNG}");
            nr += 1;
        }
    }
    let text = serde_json::to_string_pretty(session).map_err(fehler)?;
    // Erst daneben schreiben, dann umbenennen: nie eine halbe Datei in der Liste
    let halb = ordner.join(format!(".{datei}.neu"));
    std::fs::write(&halb, text).map_err(fehler)?;
    std::fs::rename(&halb, ordner.join(&datei)).map_err(fehler)?;
    log::info!("Projekt gespeichert: {datei}");
    Ok(Gespeichert { datei })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn session(name: &str) -> Value {
        json!({
            "format": "tzdg-session", "version": 1,
            "config": { "layout": "s1" },
            "posten": [{ "name": name, "kategorie": "THW", "kopien": 2,
                "vorlage": { "art": "datei", "pfad": format!("C:\\Vorlagen\\THW\\{name}.svg") } }]
        })
    }

    fn suche(dir: &Path) -> Vorlagensuche {
        Vorlagensuche { ordner: dir.join("vorlagen"), weitere: Vec::new(), nur_in_ordnern: true }
    }

    #[test]
    fn speichern_auflisten_laden() {
        let dir = tempfile::tempdir().unwrap();
        let ordner = dir.path().join("projekte");
        std::fs::create_dir_all(dir.path().join("vorlagen/THW")).unwrap();
        std::fs::write(dir.path().join("vorlagen/THW/Zug.svg"), "<svg/>").unwrap();
        assert!(liste(&ordner, &suche(dir.path())).unwrap().is_empty(), "Ordner fehlt noch");

        let g = speichern(&ordner, "Übung: 1/2", &session("Zug"), false).unwrap();
        assert_eq!(g.datei, "Übung_ 1_2.tzdg.json");
        let l = liste(&ordner, &suche(dir.path())).unwrap();
        assert_eq!((l.len(), l[0].name.as_str(), l[0].layout, l[0].anzahl), (1, "Übung_ 1_2", Layout::S1, 1));
        assert_eq!(
            l[0].bilder,
            [dir.path().join("vorlagen/THW/Zug.svg")],
            "Windows-Pfad ueber Kategorie und Name"
        );
        assert_eq!(laden(&ordner, &g.datei).unwrap(), session("Zug"));

        // Gleicher Stand: keine zweite Datei. Anderer Stand: Nummer oder ueberschreiben
        assert_eq!(speichern(&ordner, "Übung: 1/2", &session("Zug"), false).unwrap().datei, g.datei);
        assert_eq!(
            speichern(&ordner, "Übung: 1/2", &session("Trupp"), false).unwrap().datei,
            "Übung_ 1_2_2.tzdg.json"
        );
        assert_eq!(speichern(&ordner, "Übung: 1/2", &session("Gruppe"), true).unwrap().datei, g.datei);
        assert_eq!(laden(&ordner, &g.datei).unwrap(), session("Gruppe"));
        assert_eq!(liste(&ordner, &suche(dir.path())).unwrap().len(), 2);
        // Unter neuem Namen gespeichert steht auch ein gleicher Stand noch einmal in der Liste
        assert_eq!(speichern(&ordner, "Kopie", &session("Gruppe"), false).unwrap().datei, "Kopie.tzdg.json");
    }

    #[test]
    fn fremde_dateien_und_pfade() {
        let dir = tempfile::tempdir().unwrap();
        let ordner = dir.path().join("projekte");
        std::fs::create_dir_all(&ordner).unwrap();
        std::fs::write(ordner.join("kaputt.tzdg.json"), "kein json").unwrap();
        std::fs::write(ordner.join("spiel.tzdg.json"), r#"{"format":"tzdg-spiel"}"#).unwrap();
        std::fs::write(ordner.join("notiz.txt"), "x").unwrap();
        std::fs::write(dir.path().join("aussen.tzdg.json"), session("Zug").to_string()).unwrap();
        std::fs::write(ordner.join("mit_bom.tzdg.json"), format!("\u{feff}{}", session("Zug"))).unwrap();
        let l = liste(&ordner, &suche(dir.path())).unwrap();
        assert_eq!(l.iter().map(|e| e.datei.as_str()).collect::<Vec<_>>(), ["mit_bom.tzdg.json"]);
        assert!(laden(&ordner, "../aussen.tzdg.json").is_err());
        assert!(laden(&ordner, "kaputt.tzdg.json").is_err());
        assert!(speichern(&ordner, "x", &json!({ "format": "tzdg-spiel" }), false).is_err());
        assert_eq!(speichern(&ordner, "../../x", &session("A"), false).unwrap().datei, "_.._x.tzdg.json");
        assert_eq!(speichern(&ordner, " .. ", &session("B"), false).unwrap().datei, "Projekt.tzdg.json");
    }
}
