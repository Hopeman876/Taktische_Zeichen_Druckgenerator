//! `tz-web selbsttest`: Funktionsprobe fuer den Docker-Build. Prueft die kritischen Teile des
//! Images (SQLite, Schriften, Vektor-PDF, Zeitzone), damit ein kaputtes Image schon beim Bauen
//! scheitert und nicht erst im Betrieb.

use std::path::{Path, PathBuf};

use tz_core::compose::ZeichenSpec;
use tz_core::fonts::Fonts;
use tz_core::job::{exportiere, ExportAuftrag, ExportFormat, ExportPosten, GrafikCache, KeinFortschritt};
use tz_core::katalog::VorlageRef;
use tz_core::modus::Modus;
use tz_core::DruckConfig;

use crate::db::{Db, SITZUNG_SCHEMA};

/// Kleine Testvorlage (Rahmen mit Diagonalen).
const TEST_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100">
  <path d="M10 20 H90 V80 H10 Z M10 20 L90 80 M90 20 L10 80" fill="none" stroke="#00467f" stroke-width="4"/>
</svg>"##;
const TEST_TEXT: &str = "Selbsttest Ölmühle";
const PDF_KOPF: &[u8] = b"%PDF-";
const ZONEINFO: &str = "/usr/share/zoneinfo";

/// Eine Pruefung: Arbeitsordner -> Kurzinfo oder Fehlertext.
type Pruefung = fn(&Path) -> Result<String, String>;

/// Fuehrt alle Pruefungen aus; Exit-Code 0 = alles in Ordnung.
pub fn ausfuehren() -> i32 {
    let pruefungen: [(&str, Pruefung); 4] =
        [("SQLite", sqlite), ("Schriften", schriften), ("PDF", pdf), ("Zeitzone", zeitzone)];
    let ordner = std::env::temp_dir().join(format!("tzdg-selbsttest-{}", std::process::id()));
    let mut ok = true;
    for (name, pruefung) in pruefungen {
        let ergebnis =
            std::fs::create_dir_all(&ordner).map_err(|e| e.to_string()).and_then(|()| pruefung(&ordner));
        match ergebnis {
            Ok(info) => println!("[ok]     {name}: {info}"),
            Err(e) => {
                ok = false;
                println!("[FEHLER] {name}: {e}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&ordner);
    i32::from(!ok)
}

/// Datenbank als Datei (WAL) anlegen, Schema einrichten und abfragen.
fn sqlite(ordner: &Path) -> Result<String, String> {
    let db = Db::oeffnen(&ordner.join("test.db"), &[SITZUNG_SCHEMA])?;
    db.pruefen().map_err(|e| e.to_string())?;
    Ok(format!("Version {}", rusqlite::version()))
}

fn schriften(_: &Path) -> Result<String, String> {
    let n = Fonts::system().familien().len();
    if n == 0 {
        return Err("keine Schriften gefunden".into());
    }
    Ok(format!("{n} Familien"))
}

/// Exportiert ein Zeichen mit Text als PDF und prueft das Ergebnis.
fn pdf(ordner: &Path) -> Result<String, String> {
    let svg: PathBuf = ordner.join("Test.svg");
    std::fs::write(&svg, TEST_SVG).map_err(|e| e.to_string())?;
    let auftrag = ExportAuftrag {
        posten: vec![ExportPosten {
            zeichen: ZeichenSpec {
                vorlage: VorlageRef::Datei { pfad: svg },
                modus: Modus::Freitext,
                text: Some(TEST_TEXT.into()),
                ..Default::default()
            },
            kopien: 1,
        }],
        config: DruckConfig::default(),
        format: ExportFormat::PdfEinzel,
        ziel_ordner: ordner.join("aus"),
        schnittlinien: Some(true),
        zeichen_pro_datei: None,
    };
    let bericht = exportiere(&auftrag, &Fonts::system(), &GrafikCache::new(), &KeinFortschritt)
        .map_err(|e| e.to_string())?;
    let datei = bericht.dateien.first().ok_or("keine Datei erzeugt")?;
    let inhalt = std::fs::read(datei).map_err(|e| e.to_string())?;
    if !inhalt.starts_with(PDF_KOPF) {
        return Err("Ergebnis ist kein PDF".into());
    }
    Ok(format!("{} Seite(n), {} Bytes", bericht.anzahl_seiten, inhalt.len()))
}

/// `TZ` muss (falls gesetzt) eine bekannte Zeitzone sein, sonst stuenden UTC-Zeiten in den
/// Ordnernamen der Exporte.
fn zeitzone(_: &Path) -> Result<String, String> {
    match std::env::var("TZ") {
        Ok(tz) if !tz.is_empty() => {
            if Path::new(ZONEINFO).join(&tz).is_file() {
                Ok(format!("{tz}, jetzt {}", chrono::Local::now().format("%Y-%m-%d %H:%M %Z")))
            } else {
                Err(format!("unbekannte Zeitzone '{tz}' (tzdata installiert?)"))
            }
        }
        _ => Ok("TZ nicht gesetzt (UTC)".into()),
    }
}
