//! Vorlagenpfade: Gespeichert wird relativ zum Vorlagenordner, damit Verweise gueltig bleiben, wenn
//! der Ordner umzieht.

use std::path::{Component, Path, PathBuf};

use crate::BefehlErgebnis;

/// Liegt `pfad` (aufgeloest, ohne `..` und Links) in `basis`? Liefert den aufgeloesten Pfad.
pub fn im_ordner(basis: &Path, pfad: &Path) -> BefehlErgebnis<PathBuf> {
    let basis = basis.canonicalize().map_err(|e| format!("{}: {e}", basis.display()))?;
    let pfad = pfad.canonicalize().map_err(|_| format!("Datei nicht gefunden: {}", pfad.display()))?;
    if pfad.starts_with(&basis) {
        Ok(pfad)
    } else {
        Err(format!("Zugriff verweigert: {}", pfad.display()))
    }
}

/// Absoluten Vorlagenpfad in einen relativen (mit `/` getrennt) umwandeln, nur innerhalb des
/// Vorlagenordners. So bleiben gespeicherte Verweise gueltig, wenn der Ordner umzieht.
pub fn vorlage_relativ(vorlagen: &Path, pfad: &Path) -> BefehlErgebnis<String> {
    let echt = im_ordner(vorlagen, pfad)?;
    let basis = vorlagen.canonicalize().map_err(|e| e.to_string())?;
    let rel = echt.strip_prefix(&basis).map_err(|e| e.to_string())?;
    Ok(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// Relativen Pfad wieder aufloesen; `None`, wenn er nicht (mehr) im Vorlagenordner liegt.
pub fn vorlage_absolut(vorlagen: &Path, rel: &str) -> Option<PathBuf> {
    let teil = Path::new(rel);
    if teil.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    im_ordner(vorlagen, &vorlagen.join(teil)).ok()
}

/// Wie [`vorlage_absolut`], aber in der Schreibweise des Katalogs (Ordner wie eingestellt, Links nicht
/// aufgeloest), damit die Oberflaeche die Vorlage wiedererkennt.
pub fn vorlage_im_katalog(vorlagen: &Path, rel: &str) -> Option<PathBuf> {
    vorlage_absolut(vorlagen, rel)?;
    let mut pfad = vorlagen.to_path_buf();
    pfad.extend(Path::new(rel).components());
    Some(pfad)
}
