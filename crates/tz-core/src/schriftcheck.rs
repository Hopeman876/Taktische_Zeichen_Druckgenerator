//! Schriften-Check: Welche Schriften verwenden die Vorlagen eines Ordners, und welche fehlen?
//!
//! Damit lassen sich gezielt nur die benoetigten Schriften einrichten (z. B. auf der NAS) statt
//! eines ganzen Windows-Schriftenordners. Am PC nennt der Bericht die Dateien jeder Schrift;
//! [`exportiere`] kopiert sie in einen Ordner.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::fonts::Fonts;
use crate::grafik::schriften_der_vorlage;
use crate::katalog::{self, Kategorie, VorlageRef};

/// So viele Beispiel-Vorlagen nennt der Bericht je Schrift.
const MAX_BEISPIELE: usize = 5;
/// Dateiname des Berichts beim Export.
pub const BERICHT_DATEI: &str = "Schriften-Bericht.txt";

/// Zustand einer Schrift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SchriftStatus {
    /// Fehlt; der Text wird mit der Standardschrift gezeichnet.
    Fehlt,
    /// Fehlt; eine in der Vorlage genannte Ersatzschrift greift.
    Ersetzt,
    /// Installiert bzw. im Schriften-Ordner.
    Vorhanden,
}

/// Eine Schrift im Bericht.
#[derive(Debug, Clone, Serialize)]
pub struct SchriftEintrag {
    pub familie: String,
    pub status: SchriftStatus,
    /// Ersatzschriften aus den Vorlagen (nur bei [`SchriftStatus::Ersetzt`]).
    pub ersetzt_durch: Vec<String>,
    /// Anzahl Vorlagen, die die Schrift verwenden.
    pub vorlagen: usize,
    /// Einige dieser Vorlagen (Pfad relativ zum Vorlagenordner).
    pub beispiele: Vec<String>,
    /// Schriftdateien der Familie (nur wenn vorhanden).
    pub dateien: Vec<PathBuf>,
}

/// Ergebnis des Schriften-Checks.
#[derive(Debug, Clone, Serialize)]
pub struct SchriftBericht {
    /// Geprueft wurden so viele Vorlagen (alle Formate).
    pub vorlagen: usize,
    /// Vorlagen, die sich nicht lesen liessen (relativer Pfad: Fehler).
    pub nicht_lesbar: Vec<String>,
    /// Fehlende zuerst, dann ersetzte, dann vorhandene; je nach Haeufigkeit.
    pub schriften: Vec<SchriftEintrag>,
}

impl SchriftBericht {
    /// Anzahl fehlender Schriften (fehlend oder ersetzt).
    pub fn fehlend(&self) -> usize {
        self.schriften.iter().filter(|s| s.status != SchriftStatus::Vorhanden).count()
    }
}

fn vorlagen_von(k: &Kategorie, aus: &mut Vec<PathBuf>) {
    for v in &k.vorlagen {
        if let VorlageRef::Datei { pfad } = &v.vorlage {
            aus.push(pfad.clone());
        }
    }
    k.unterkategorien.iter().for_each(|u| vorlagen_von(u, aus));
}

fn relativ(wurzel: &Path, pfad: &Path) -> String {
    pfad.strip_prefix(wurzel).unwrap_or(pfad).to_string_lossy().replace('\\', "/")
}

/// Prueft alle Vorlagen unter `wurzel` (parallel).
pub fn pruefe(wurzel: &Path, fonts: &Fonts) -> Result<SchriftBericht> {
    let mut pfade = Vec::new();
    vorlagen_von(&katalog::scan(wurzel)?, &mut pfade);
    let ergebnisse: Vec<(String, Result<_>)> =
        pfade.par_iter().map(|p| (relativ(wurzel, p), schriften_der_vorlage(p, fonts))).collect();

    struct Sammel {
        status: SchriftStatus,
        ersatz: Vec<String>,
        vorlagen: Vec<String>,
    }
    let mut je_familie: BTreeMap<String, Sammel> = BTreeMap::new();
    let mut nicht_lesbar = Vec::new();
    for (rel, ergebnis) in ergebnisse {
        let schriften = match ergebnis {
            Ok(s) => s,
            Err(e) => {
                nicht_lesbar.push(format!("{rel}: {e}"));
                continue;
            }
        };
        for s in schriften {
            let status = match (&s.vorhanden, &s.ersatz) {
                (true, _) => SchriftStatus::Vorhanden,
                (false, Some(_)) => SchriftStatus::Ersetzt,
                (false, None) => SchriftStatus::Fehlt,
            };
            let e = je_familie.entry(s.familie).or_insert(Sammel {
                status,
                ersatz: Vec::new(),
                vorlagen: Vec::new(),
            });
            // Fehlt die Schrift in einer Vorlage ganz, ist das schwerer als ein Ersatz
            e.status = e.status.min(status);
            if let Some(ersatz) = s.ersatz {
                if !e.ersatz.contains(&ersatz) {
                    e.ersatz.push(ersatz);
                }
            }
            if e.vorlagen.last() != Some(&rel) {
                e.vorlagen.push(rel.clone());
            }
        }
    }
    let mut schriften: Vec<SchriftEintrag> = je_familie
        .into_iter()
        .map(|(familie, s)| SchriftEintrag {
            dateien: if s.status == SchriftStatus::Vorhanden { fonts.dateien(&familie) } else { Vec::new() },
            ersetzt_durch: if s.status == SchriftStatus::Ersetzt { s.ersatz } else { Vec::new() },
            vorlagen: s.vorlagen.len(),
            beispiele: s.vorlagen.into_iter().take(MAX_BEISPIELE).collect(),
            status: s.status,
            familie,
        })
        .collect();
    schriften.sort_by(|a, b| {
        a.status.cmp(&b.status).then(b.vorlagen.cmp(&a.vorlagen)).then(a.familie.cmp(&b.familie))
    });
    nicht_lesbar.sort();
    Ok(SchriftBericht { vorlagen: pfade.len(), nicht_lesbar, schriften })
}

/// Bericht als Text (fuer Download, Export-Ordner und Kommandozeile).
pub fn text(b: &SchriftBericht) -> String {
    let mut t = String::from("Schriften-Bericht – Taktische Zeichen Druckgenerator\n\n");
    let schriften = match b.schriften.len() {
        1 => "1 Schrift".to_string(),
        n => format!("{n} Schriften"),
    };
    t += &format!("{} Vorlagen geprüft, {schriften} verwendet, davon {} fehlend.\n", b.vorlagen, b.fehlend());
    for (titel, status) in [
        ("FEHLEN (Standardschrift wird verwendet)", SchriftStatus::Fehlt),
        ("FEHLEN (Ersatzschrift aus der Vorlage wird verwendet)", SchriftStatus::Ersetzt),
        ("VORHANDEN", SchriftStatus::Vorhanden),
    ] {
        let liste: Vec<&SchriftEintrag> = b.schriften.iter().filter(|s| s.status == status).collect();
        if liste.is_empty() {
            continue;
        }
        t += &format!("\n{titel}\n");
        for s in liste {
            t += &format!("  {} – in {} Vorlage(n)", s.familie, s.vorlagen);
            if !s.ersetzt_durch.is_empty() {
                t += &format!(", ersetzt durch {}", s.ersetzt_durch.join(", "));
            }
            t += &format!("\n    z. B. {}\n", s.beispiele.join(", "));
            for d in &s.dateien {
                t += &format!("    Datei: {}\n", d.display());
            }
        }
    }
    if !b.nicht_lesbar.is_empty() {
        t += &format!("\nNICHT LESBAR ({})\n", b.nicht_lesbar.len());
        for n in &b.nicht_lesbar {
            t += &format!("  {n}\n");
        }
    }
    t
}

/// Kopiert die Dateien aller vorhandenen, verwendeten Schriften nach `ziel` und legt den
/// Bericht daneben. Liefert die kopierten Dateien.
pub fn exportiere(b: &SchriftBericht, ziel: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(ziel).map_err(|e| Error::io(ziel, e))?;
    let mut kopiert = Vec::new();
    for quelle in b.schriften.iter().flat_map(|s| &s.dateien) {
        let Some(name) = quelle.file_name() else { continue };
        let neu = ziel.join(name);
        if kopiert.contains(&neu) {
            continue;
        }
        std::fs::copy(quelle, &neu).map_err(|e| Error::io(quelle, e))?;
        kopiert.push(neu);
    }
    let bericht = ziel.join(BERICHT_DATEI);
    std::fs::write(&bericht, text(b)).map_err(|e| Error::io(&bericht, e))?;
    Ok(kopiert)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20">"#;

    fn vorlage(dir: &Path, name: &str, familie: &str) {
        std::fs::write(
            dir.join(name),
            format!(r#"{SVG}<text x="1" y="15" font-family="{familie}">A</text></svg>"#),
        )
        .unwrap();
    }

    #[test]
    fn bericht_nennt_fehlende_ersetzte_und_vorhandene() {
        let fonts = Fonts::system();
        // Eine installierte Schrift mit schlichtem Namen (Sonderzeichen stoeren im font-family-Attribut)
        let schlicht = |n: &String| n.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ');
        let Some(da) = fonts.familien().into_iter().find(schlicht) else { return };
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("THW")).unwrap();
        vorlage(dir.path(), "a.svg", "Gibt-Es-Nicht-1");
        vorlage(&dir.path().join("THW"), "b.svg", "Gibt-Es-Nicht-1");
        vorlage(dir.path(), "c.svg", &format!("Gibt-Es-Nicht-2, '{da}'"));
        vorlage(dir.path(), "d.svg", &format!("'{da}'"));
        std::fs::write(dir.path().join("kaputt.svg"), "<svg").unwrap();

        let b = pruefe(dir.path(), &fonts).unwrap();
        assert_eq!(b.vorlagen, 5);
        assert_eq!(b.nicht_lesbar.len(), 1);
        assert_eq!(b.fehlend(), 2);
        let erste = &b.schriften[0];
        assert_eq!(
            (erste.familie.as_str(), erste.status, erste.vorlagen),
            ("Gibt-Es-Nicht-1", SchriftStatus::Fehlt, 2)
        );
        assert!(erste.beispiele.contains(&"THW/b.svg".to_string()), "Pfade relativ zum Vorlagenordner");
        assert_eq!(b.schriften[1].status, SchriftStatus::Ersetzt);
        assert_eq!(b.schriften[1].ersetzt_durch, vec![da.clone()]);
        let vorhanden = b.schriften.iter().find(|s| s.familie == da).unwrap();
        assert_eq!(vorhanden.status, SchriftStatus::Vorhanden);

        let t = text(&b);
        assert!(t.contains("Gibt-Es-Nicht-1 – in 2 Vorlage(n)"));
        assert!(t.contains("NICHT LESBAR (1)"));

        let ziel = dir.path().join("export");
        let kopiert = exportiere(&b, &ziel).unwrap();
        assert_eq!(kopiert.len(), vorhanden.dateien.len());
        assert!(ziel.join(BERICHT_DATEI).is_file());
    }

    /// Schlanke Schriftausstattung (wie auf einer NAS oder dem CI-Rechner): ohne
    /// "Times New Roman" darf eine ganz fehlende Schrift nicht samt Text verschwinden.
    #[test]
    fn fehlende_schrift_ohne_times_new_roman() {
        let ordner = ["/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/truetype/liberation"];
        let mut db = usvg::fontdb::Database::new();
        ordner.iter().map(Path::new).filter(|p| p.is_dir()).for_each(|p| db.load_fonts_dir(p));
        if db.is_empty() {
            return;
        }
        let fonts = Fonts::from_db(db);
        assert!(!fonts.hat_familie("Times New Roman"));
        let dir = tempfile::tempdir().unwrap();
        vorlage(dir.path(), "a.svg", "Gibt-Es-Nicht-1");
        let b = pruefe(dir.path(), &fonts).unwrap();
        assert_eq!(b.schriften.len(), 1, "Text bleibt erhalten und die Schrift wird gemeldet");
        assert_eq!(b.schriften[0].status, SchriftStatus::Fehlt);
    }
}
