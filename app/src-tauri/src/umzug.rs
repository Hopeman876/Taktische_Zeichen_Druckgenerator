//! Umzug der App-Daten nach dem Wechsel der App-Kennung (nach v2.3.0).
//!
//! Windows legt Einstellungen und Browserdaten der Oberflaeche unter der Kennung ab. Beim ersten
//! Start mit der neuen Kennung werden die Ordner der alten umbenannt, damit nichts verloren geht.

use std::ffi::OsString;
use std::path::Path;

/// Kennung bis einschliesslich v2.3.0; steht nur noch hier und in `installer-hooks.nsh`, um alte
/// Daten zu finden.
const ALTE_KENNUNG: &str = "de.thw.taktische-zeichen-druckgenerator";
/// Umgebungsvariablen der Ordner, in denen Windows App-Daten ablegt (Einstellungen, WebView2).
const DATEN_VARIABLEN: [&str; 2] = ["APPDATA", "LOCALAPPDATA"];

/// Benennt die Datenordner der alten Kennung um. Muss vor dem Oeffnen des Fensters laufen, weil
/// WebView2 seinen Ordner dann anlegt. Gibt Meldungen fuer das Protokoll zurueck.
pub fn alte_daten_uebernehmen(kennung: &str, variable: impl Fn(&str) -> Option<OsString>) -> Vec<String> {
    DATEN_VARIABLEN
        .iter()
        .filter_map(|name| variable(name))
        .filter_map(|basis| ordner_umbenennen(Path::new(&basis), kennung))
        .collect()
}

/// Ein vorhandener neuer Ordner bleibt unangetastet.
fn ordner_umbenennen(basis: &Path, kennung: &str) -> Option<String> {
    let alt = basis.join(ALTE_KENNUNG);
    let neu = basis.join(kennung);
    if !alt.is_dir() || neu.exists() {
        return None;
    }
    Some(match std::fs::rename(&alt, &neu) {
        Ok(()) => format!("Daten uebernommen: {} -> {}", alt.display(), neu.display()),
        Err(e) => format!("Daten aus {} nicht uebernommen: {e}", alt.display()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEU: &str = "io.github.test";

    fn leerer_ordner(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn old_folder_is_renamed() {
        let dir = leerer_ordner("tz_umzug_alt");
        std::fs::create_dir_all(dir.join(ALTE_KENNUNG)).unwrap();
        std::fs::write(dir.join(ALTE_KENNUNG).join("settings.json"), "{}").unwrap();
        let meldungen =
            alte_daten_uebernehmen(NEU, |v| (v == "APPDATA").then(|| dir.clone().into_os_string()));
        assert_eq!(meldungen.len(), 1);
        assert!(dir.join(NEU).join("settings.json").is_file());
        assert!(!dir.join(ALTE_KENNUNG).exists());
    }

    #[test]
    fn existing_new_folder_is_kept() {
        let dir = leerer_ordner("tz_umzug_neu");
        std::fs::create_dir_all(dir.join(ALTE_KENNUNG)).unwrap();
        std::fs::create_dir_all(dir.join(NEU)).unwrap();
        std::fs::write(dir.join(NEU).join("settings.json"), "neu").unwrap();
        assert!(alte_daten_uebernehmen(NEU, |_| Some(dir.clone().into_os_string())).is_empty());
        assert_eq!(std::fs::read_to_string(dir.join(NEU).join("settings.json")).unwrap(), "neu");
    }

    #[test]
    fn nothing_happens_without_old_data() {
        let dir = leerer_ordner("tz_umzug_leer");
        assert!(alte_daten_uebernehmen(NEU, |_| Some(dir.clone().into_os_string())).is_empty());
        assert!(alte_daten_uebernehmen(NEU, |_| None).is_empty());
        assert!(!dir.join(NEU).exists());
    }
}
