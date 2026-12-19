//! Generische Beispielzeichen fuer die Einfuehrungstour, wenn der Vorlagenordner leer ist.
//!
//! Einfache geometrische Formen (keine echten taktischen Zeichen), damit die Tour Auswahl,
//! Druckvorschau und Spielfelder mit Inhalt zeigen kann. Sie werden als SVG-Dateien in einen
//! eigenen Ordner geschrieben und laufen danach durch dieselbe Pipeline wie jede Vorlage.

use std::path::Path;

use crate::error::{Error, Result};
use crate::katalog::{VorlageFormat, VorlageInfo, VorlageRef};

/// Name des Unterordners (im Datenordner), in dem die Beispielzeichen liegen.
pub const BEISPIEL_ORDNER: &str = "beispiele";

/// Kantenlaenge der Zeichenflaeche (SVG-Einheiten).
const GROESSE: u32 = 100;
/// Strichstaerke des Umrisses.
const STRICH: u32 = 6;

/// Farben: (Name im Zeichennamen, Umriss, Fuellung).
const FARBEN: [(&str, &str, &str); 2] = [("rot", "#c8202a", "#fbe3e4"), ("blau", "#1d4f9c", "#e1eaf7")];

/// Formen: (Name, SVG-Element ohne Farbattribute).
const FORMEN: [(&str, &str); 6] = [
    ("Rechteck", r#"<rect x="8" y="22" width="84" height="56"/>"#),
    ("Kreis", r#"<circle cx="50" cy="50" r="40"/>"#),
    ("Dreieck", r#"<polygon points="50,10 92,86 8,86"/>"#),
    ("Raute", r#"<polygon points="50,6 94,50 50,94 6,50"/>"#),
    ("Sechseck", r#"<polygon points="27,12 73,12 94,50 73,88 27,88 6,50"/>"#),
    ("Quadrat", r#"<rect x="14" y="14" width="72" height="72"/>"#),
];

/// Inneres Merkmal je Farbe, damit sich gleiche Formen auch ohne Farbe unterscheiden.
const MERKMALE: [&str; 2] =
    [r#"<circle cx="50" cy="54" r="9"/>"#, r#"<rect x="32" y="48" width="36" height="10"/>"#];

/// Dateiname (ohne Endung) und SVG-Inhalt aller Beispielzeichen.
pub fn alle() -> Vec<(String, String)> {
    let mut liste = Vec::with_capacity(FORMEN.len() * FARBEN.len());
    for (i, (farbe, umriss, fuellung)) in FARBEN.iter().enumerate() {
        for (form, element) in FORMEN {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{GROESSE}" height="{GROESSE}" viewBox="0 0 {GROESSE} {GROESSE}"><g fill="{fuellung}" stroke="{umriss}" stroke-width="{STRICH}" stroke-linejoin="round">{element}</g><g fill="{umriss}">{merkmal}</g></svg>"#,
                merkmal = MERKMALE[i],
            );
            liste.push((format!("{form} {farbe}"), svg));
        }
    }
    liste
}

/// Schreibt die Beispielzeichen nach `ordner` (fehlende oder veraenderte Dateien) und liefert
/// sie als Vorlagen.
pub fn bereitstellen(ordner: &Path) -> Result<Vec<VorlageInfo>> {
    std::fs::create_dir_all(ordner).map_err(|e| Error::io(ordner, e))?;
    alle()
        .into_iter()
        .map(|(name, svg)| {
            let pfad = ordner.join(format!("{name}.svg"));
            if std::fs::read_to_string(&pfad).ok().as_deref() != Some(svg.as_str()) {
                std::fs::write(&pfad, &svg).map_err(|e| Error::io(&pfad, e))?;
            }
            Ok(VorlageInfo { name, format: VorlageFormat::Svg, vorlage: VorlageRef::Datei { pfad } })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::Fonts;

    #[test]
    fn beispiele_sind_ladbare_vorlagen() {
        let dir = tempfile::tempdir().unwrap();
        let fonts = Fonts::from_db(usvg::fontdb::Database::new());
        let liste = bereitstellen(dir.path()).unwrap();
        assert_eq!(liste.len(), FORMEN.len() * FARBEN.len());
        let mut namen: Vec<_> = liste.iter().map(|v| v.name.clone()).collect();
        namen.dedup();
        assert_eq!(namen.len(), liste.len(), "Namen eindeutig");
        for v in &liste {
            let VorlageRef::Datei { pfad } = &v.vorlage else { panic!("Datei erwartet") };
            let g = crate::grafik::lade(pfad, &fonts).unwrap();
            assert!(g.inhalt.w > 0.0 && g.inhalt.h > 0.0, "{}", v.name);
        }
        // Zweiter Aufruf ueberschreibt nichts und liefert dieselben Vorlagen
        assert_eq!(bereitstellen(dir.path()).unwrap().len(), liste.len());
    }
}
