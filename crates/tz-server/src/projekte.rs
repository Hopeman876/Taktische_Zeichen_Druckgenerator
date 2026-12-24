//! Dauerhaft gespeicherte Projekte der Web-App: normale Projektdateien (`*.tzdg.json`) im Ordner
//! `DATA_DIR/projekte`. Lesen und Schreiben der Dateien: [`crate::ablage`].

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use tz_befehle::BefehlErgebnis;
use tz_core::config::Layout;
use tz_core::katalog::VorlageRef;
use tz_core::uebersicht::Vorlagensuche;

use crate::ablage::{Ablage, Gespeichert};

/// Kennung der Projektdateien (wie beim Speichern in der PC-App).
const FORMAT: &str = "tzdg-session";
/// Vorschaubilder je Projekt in der Liste.
const VORSCHAU_BILDER: usize = 3;
const KEIN_PROJEKT: &str = "Das ist keine Projektdatei des Druckgenerators";
const ABLAGE: Ablage<Kopf> =
    Ablage { endung: ".tzdg.json", art: "Projekt", falsche_datei: KEIN_PROJEKT, kopf };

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

fn kopf(session: &Value) -> BefehlErgebnis<Kopf> {
    let kopf: Kopf = Kopf::deserialize(session).map_err(|_| KEIN_PROJEKT.to_string())?;
    if kopf.format == FORMAT {
        Ok(kopf)
    } else {
        Err(KEIN_PROJEKT.into())
    }
}

/// Alle Projekte, neueste zuerst.
pub fn liste(ordner: &Path, suche: &Vorlagensuche) -> BefehlErgebnis<Vec<ProjektEintrag>> {
    let eintraege = ABLAGE.liste(ordner)?.into_iter().map(|e| ProjektEintrag {
        datei: e.datei,
        name: e.name,
        layout: e.kopf.config.layout,
        anzahl: e.kopf.posten.len(),
        geaendert: e.geaendert,
        bilder: e
            .kopf
            .posten
            .iter()
            .filter_map(|p| match &p.vorlage {
                VorlageRef::Datei { pfad } => suche.finde(pfad, &p.kategorie, &p.name),
                VorlageRef::Blanko { .. } => None,
            })
            .take(VORSCHAU_BILDER)
            .collect(),
    });
    Ok(eintraege.collect())
}

pub fn laden(ordner: &Path, datei: &str) -> BefehlErgebnis<Value> {
    ABLAGE.laden(ordner, datei)
}

pub fn speichern(
    ordner: &Path,
    name: &str,
    session: &Value,
    ueberschreiben: bool,
) -> BefehlErgebnis<Gespeichert> {
    ABLAGE.speichern(ordner, name, session, ueberschreiben)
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
