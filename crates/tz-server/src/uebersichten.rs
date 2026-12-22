//! Dauerhaft gespeicherte Uebersichten fuer Sortierkoffer: Uebersichtsdateien
//! (`*.tzdg-uebersicht.json`) im Ordner `DATA_DIR/uebersichten`, siehe [`crate::ablage`].

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use tz_befehle::BefehlErgebnis;
use tz_core::uebersicht::{SESSION_ENDUNG, SESSION_FORMAT};

use crate::ablage::{Ablage, Gespeichert};

const KEINE_UEBERSICHT: &str = "Das ist keine Übersichtsdatei des Druckgenerators";
const ABLAGE: Ablage<Kopf> =
    Ablage { endung: SESSION_ENDUNG, art: "Übersicht", falsche_datei: KEINE_UEBERSICHT, kopf };

/// Was die Liste aus einer Uebersichtsdatei braucht.
#[derive(Deserialize)]
struct Kopf {
    format: String,
    uebersicht: KopfUebersicht,
}

#[derive(Deserialize)]
struct KopfUebersicht {
    koffer: Vec<KopfKoffer>,
}

#[derive(Deserialize)]
struct KopfKoffer {
    #[serde(default)]
    ueberschrift: String,
    #[serde(default)]
    zellen: Vec<KopfZelle>,
}

#[derive(Deserialize)]
struct KopfZelle {
    #[serde(default)]
    zeichen: Option<String>,
}

/// Eintrag der Liste.
#[derive(Debug, Serialize)]
pub struct UebersichtEintrag {
    pub datei: String,
    pub name: String,
    /// Anzahl Koffer.
    pub koffer: usize,
    /// Anzahl Zeichen auf den Blaettern.
    pub zeichen: usize,
    /// Nicht leere Ueberschriften der Koffer.
    pub ueberschriften: Vec<String>,
    /// Zuletzt geaendert (Millisekunden seit 1970).
    pub geaendert: u64,
}

fn kopf(datei: &Value) -> BefehlErgebnis<Kopf> {
    Kopf::deserialize(datei)
        .ok()
        .filter(|k| k.format == SESSION_FORMAT)
        .ok_or_else(|| KEINE_UEBERSICHT.to_string())
}

/// Alle Uebersichten, neueste zuerst.
pub fn liste(ordner: &Path) -> BefehlErgebnis<Vec<UebersichtEintrag>> {
    let eintraege = ABLAGE.liste(ordner)?.into_iter().map(|e| {
        let koffer = e.kopf.uebersicht.koffer;
        UebersichtEintrag {
            datei: e.datei,
            name: e.name,
            geaendert: e.geaendert,
            koffer: koffer.len(),
            zeichen: koffer.iter().flat_map(|k| &k.zellen).filter(|z| z.zeichen.is_some()).count(),
            ueberschriften: koffer
                .into_iter()
                .map(|k| k.ueberschrift)
                .filter(|u| !u.trim().is_empty())
                .collect(),
        }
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
    use tz_core::uebersicht::Uebersicht;

    fn session(ueberschrift: &str) -> Value {
        let mut u = serde_json::to_value(Uebersicht::default()).unwrap();
        u["koffer"][0]["ueberschrift"] = json!(ueberschrift);
        u["koffer"][0]["zellen"] = json!([{ "zeichen": "a" }, { "zeichen": null }]);
        json!({ "format": SESSION_FORMAT, "version": 1, "uebersicht": u })
    }

    #[test]
    fn speichern_auflisten_laden() {
        let dir = tempfile::tempdir().unwrap();
        let ordner = dir.path().join("uebersichten");
        assert!(liste(&ordner).unwrap().is_empty(), "Ordner fehlt noch");

        let g = speichern(&ordner, "Koffer 1/2", &session("Führung"), false).unwrap();
        assert_eq!((g.datei.as_str(), g.name.as_str()), ("Koffer 1_2.tzdg-uebersicht.json", "Koffer 1_2"));
        let l = liste(&ordner).unwrap();
        assert_eq!((l.len(), l[0].name.as_str(), l[0].koffer, l[0].zeichen), (1, "Koffer 1_2", 1, 1));
        assert_eq!(l[0].ueberschriften, ["Führung"]);
        assert_eq!(laden(&ordner, &g.datei).unwrap(), session("Führung"));

        // Ohne `ueberschreiben` bleibt der alte Stand erhalten
        let zweite = speichern(&ordner, &g.name, &session("Zug"), false).unwrap();
        assert_eq!(zweite.name, "Koffer 1_2_2");
        speichern(&ordner, &g.name, &session("Trupp"), true).unwrap();
        assert_eq!(laden(&ordner, &g.datei).unwrap(), session("Trupp"));
        assert_eq!(liste(&ordner).unwrap().len(), 2);
    }

    #[test]
    fn projektdateien_und_pfade_abgelehnt() {
        let dir = tempfile::tempdir().unwrap();
        let ordner = dir.path().join("uebersichten");
        assert!(speichern(&ordner, "x", &json!({ "format": "tzdg-session", "posten": [] }), false).is_err());
        speichern(dir.path(), "aussen", &session("A"), false).unwrap();
        speichern(&ordner, "../innen", &session("A"), false).unwrap();
        assert_eq!(liste(&ordner).unwrap()[0].datei, "_innen.tzdg-uebersicht.json");
        assert!(laden(&ordner, "../aussen.tzdg-uebersicht.json").is_err());
    }
}
