//! Gemeinsame Befehle der Oberflaechen: Die Desktop-App (Tauri) und der Web-Server (`tz-web`)
//! rufen dieselben Funktionen auf und liefern dieselben Antworten. So gibt es Vorschau,
//! Miniaturen, Spiel- und Massblattvorschau und die Einstellungen nur einmal.
//!
//! Alle Funktionen sind blockierend (Rendering); die Aufrufer verlegen sie in einen
//! Hintergrund-Thread. Fehler sind Texte fuer die Oberflaeche.

pub mod pfade;
pub mod sets;

use std::path::{Path, PathBuf};

use base64::Engine;
use serde::{Deserialize, Serialize};

use tz_core::beispiele;
use tz_core::compose::{ComposeOptionen, Hinweis, ZeichenSpec};
use tz_core::config::DruckConfig;
use tz_core::export::bogen::BogenLayout;
use tz_core::export::{massblatt, raster};
use tz_core::fonts::Fonts;
use tz_core::job::{self, ExportFormat, GrafikCache};
use tz_core::katalog::{self, Kategorie, VorlageInfo};
use tz_core::modus::{Modus, ModusInfo};
use tz_core::spiel::{self, Spiel, SpielInfo, SpielZeichen, Spielart};
use tz_core::uebersicht::{self, Aufbau, GrafikStatus, Uebersicht, UebersichtInfo, Vorlagensuche};

/// Dateiname der Einstellungen im Datenordner.
pub const EINSTELLUNGEN_DATEI: &str = "settings.json";
/// Aufloesung (min, max) der Spiel-Vorschau in dpi.
const SPIEL_VORSCHAU_DPI: (f64, f64) = (30.0, 300.0);
/// Aufloesung (min, max) der Massblatt-Vorschau in dpi.
const MASSBLATT_DPI: (f64, f64) = (50.0, 300.0);
/// Aufloesung (min, max) der Vorschau eines Uebersichtsblatts in dpi.
const UEBERSICHT_DPI: (f64, f64) = (30.0, 300.0);
/// Groesse (min, max) der Zeichen-Vorschau in px.
const VORSCHAU_PX: (u32, u32) = (64, 2400);
/// Groesse (min, max) der Miniaturen in px.
const MINIATUR_PX: (u32, u32) = (16, 512);

/// Ergebnis eines Befehls; der Fehler ist ein Text fuer die Oberflaeche.
pub type BefehlErgebnis<T> = Result<T, String>;

/// Meldet einen Fehler im Log und gibt ihn als Text zurueck.
pub fn fehler(e: impl std::fmt::Display) -> String {
    let text = e.to_string();
    log::error!("{text}");
    text
}

/// PNG als Data-URL fuer `<img src>`.
pub fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

/// Wo die Oberflaeche laeuft (steuert z.B. Datei-Dialoge oder Downloads).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plattform {
    Desktop,
    Web,
}

/// Persistente App-Einstellungen.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppEinstellungen {
    pub config: DruckConfig,
    pub vorlagen_ordner: Option<PathBuf>,
    pub ausgabe_ordner: Option<PathBuf>,
    pub export_format: Option<ExportFormat>,
    pub standard_modus: Modus,
    pub oberflaeche: Oberflaeche,
    /// Bereiche, deren Tour schon gesehen wurde (startet dann nicht mehr automatisch).
    /// Nur PC-App; die Web-Version merkt sie je Browser.
    pub touren_gesehen: Vec<String>,
}

/// Vom Benutzer gezogene Bereichsgroessen (Werte werden in der Oberflaeche begrenzt).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Oberflaeche {
    /// Breite der Kategorienspalte in px.
    pub kategorien_px: f64,
    /// Breite der Vorschau in px.
    pub vorschau_px: f64,
    /// Anteil der Vorlagen an der Hoehe der Mitte (0..1).
    pub vorlagen_anteil: f64,
    /// Kachelbreite der Vorlagen-Miniaturen in px (Zoom).
    pub vorlagen_zoom: f64,
}

impl Default for Oberflaeche {
    fn default() -> Self {
        Self { kategorien_px: 240.0, vorschau_px: 400.0, vorlagen_anteil: 0.5, vorlagen_zoom: 104.0 }
    }
}

/// Jahre im Urheberrechtsvermerk (auch in README.md und tauri.conf.json).
const COPYRIGHT_JAHRE: &str = "2025–2026";

#[derive(Serialize)]
pub struct AppInfo {
    pub version: &'static str,
    pub programm: &'static str,
    /// Urheberrechtsvermerk (Jahre und Autor).
    pub copyright: String,
    pub lizenz: &'static str,
    /// Adresse des Quellcodes.
    pub quellcode: &'static str,
    pub plattform: Plattform,
    pub modi: Vec<ModusInfo>,
    pub spiele: Vec<SpielInfo>,
    pub blanko: Kategorie,
    pub standard_vorlagen_ordner: PathBuf,
    pub standard_ausgabe_ordner: PathBuf,
    pub werkseinstellungen: DruckConfig,
    /// Ordner mit settings.json und Logs.
    pub daten_ordner: PathBuf,
    /// Standard-Bereichsgroessen (fuer "Ansicht zuruecksetzen").
    pub standard_oberflaeche: Oberflaeche,
    /// Bietet der Server Online-Bingo an? (Desktop-App: nie)
    pub online_bingo: bool,
    /// Bietet der Server Online-Schiffe-versenken an? (Desktop-App: nie)
    pub online_schiffe: bool,
    /// Bietet der Server Online-Memory an? (Desktop-App: nie)
    pub online_memory: bool,
    /// Vorgaben und Grenzen der Uebersichtsblaetter fuer Sortierkoffer.
    pub uebersicht: UebersichtInfo,
}

/// Ordner, die eine Oberflaeche fuer `app_info` kennt.
pub struct Ordner {
    pub vorlagen: PathBuf,
    pub ausgabe: PathBuf,
    pub daten: PathBuf,
}

pub fn app_info(plattform: Plattform, ordner: Ordner) -> AppInfo {
    AppInfo {
        version: job::VERSION,
        programm: job::PROGRAMM,
        copyright: format!("© {COPYRIGHT_JAHRE} {}", env!("CARGO_PKG_AUTHORS")),
        lizenz: env!("CARGO_PKG_LICENSE"),
        quellcode: env!("CARGO_PKG_REPOSITORY"),
        plattform,
        modi: Modus::ALLE.iter().map(|m| m.info()).collect(),
        spiele: Spielart::ALLE.iter().map(|a| a.info()).collect(),
        blanko: katalog::blanko_kategorie(),
        standard_vorlagen_ordner: ordner.vorlagen,
        standard_ausgabe_ordner: ordner.ausgabe,
        werkseinstellungen: DruckConfig::default(),
        daten_ordner: ordner.daten,
        standard_oberflaeche: Oberflaeche::default(),
        online_bingo: false,
        online_schiffe: false,
        online_memory: false,
        uebersicht: UebersichtInfo::neu(),
    }
}

/// Liest die Einstellungen; fehlt die Datei oder ist sie unlesbar, gelten die Werkseinstellungen.
pub fn einstellungen_laden(pfad: &Path) -> AppEinstellungen {
    match std::fs::read_to_string(pfad) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("{} unlesbar ({e}), verwende Werkseinstellungen", pfad.display());
            AppEinstellungen::default()
        }),
        Err(_) => AppEinstellungen::default(),
    }
}

pub fn einstellungen_speichern(pfad: &Path, einstellungen: &AppEinstellungen) -> BefehlErgebnis<()> {
    if let Some(dir) = pfad.parent() {
        std::fs::create_dir_all(dir).map_err(fehler)?;
    }
    let text = serde_json::to_string_pretty(einstellungen).map_err(fehler)?;
    std::fs::write(pfad, text).map_err(fehler)
}

#[derive(Serialize)]
pub struct VorschauAntwort {
    /// PNG als Data-URL.
    pub bild: String,
    pub hinweise: Vec<Hinweis>,
    pub breite_mm: f64,
    pub hoehe_mm: f64,
    /// Text passt nicht in 2 Zeilen, eine 3. Zeile waere moeglich.
    pub dritte_zeile_moeglich: bool,
}

/// Vorschau eines einzelnen Zeichens.
pub fn vorschau(
    zeichen: &ZeichenSpec,
    config: &DruckConfig,
    schnittlinien: bool,
    max_px: u32,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> BefehlErgebnis<VorschauAntwort> {
    let k = job::komponiere(
        zeichen,
        config,
        fonts,
        cache,
        ComposeOptionen { schnittlinien, ..Default::default() },
    )
    .map_err(fehler)?;
    let png = raster::vorschau(&k, fonts, max_px.clamp(VORSCHAU_PX.0, VORSCHAU_PX.1)).map_err(fehler)?;
    Ok(VorschauAntwort {
        bild: data_url(&png),
        hinweise: k.hinweise,
        breite_mm: k.geometrie.datei.w,
        hoehe_mm: k.geometrie.datei.h,
        dritte_zeile_moeglich: k.dritte_zeile_moeglich,
    })
}

/// Generische Beispielzeichen der Tour (fuer einen leeren Vorlagenordner), abgelegt in `ordner`.
pub fn beispiel_zeichen(ordner: &Path) -> BefehlErgebnis<Vec<VorlageInfo>> {
    beispiele::bereitstellen(ordner).map_err(fehler)
}

/// Miniatur einer Vorlage als Data-URL.
pub fn miniatur(pfad: &Path, max_px: u32, fonts: &Fonts, cache: &GrafikCache) -> BefehlErgebnis<String> {
    let g = cache.hole(pfad, fonts).map_err(fehler)?;
    raster::miniatur(&g, max_px.clamp(MINIATUR_PX.0, MINIATUR_PX.1)).map(|p| data_url(&p)).map_err(fehler)
}

/// Raster eines Spiels und die vorgeschlagene Anzahl Zeichen.
#[derive(Serialize)]
pub struct SpielRasterAntwort {
    #[serde(flatten)]
    pub layout: BogenLayout,
    /// Standard fuer "Anzahl Zeichen" (Memory: mind. 2 volle Seitenbloecke, Quiz: eine volle
    /// Seite, Bingo: doppelt so viele wie Felder).
    pub standard_anzahl: usize,
}

pub fn spiel_raster(
    art: Spielart,
    config: &DruckConfig,
    anzahl: usize,
) -> BefehlErgebnis<SpielRasterAntwort> {
    Ok(SpielRasterAntwort {
        layout: spiel::spiel_raster(config, art, anzahl).map_err(fehler)?,
        standard_anzahl: spiel::standard_anzahl(config, art).map_err(fehler)?,
    })
}

/// Vorschau einer Spielseite samt Angaben zum ganzen Spiel (Blaettern, Namen, Hinweise).
#[derive(Serialize)]
pub struct SpielVorschauAntwort {
    /// PNG als Data-URL.
    pub bild: String,
    /// Beschriftung aller Seiten in Druckreihenfolge, z.B. "Quizseite 1 von 2".
    pub seiten: Vec<String>,
    /// Namen auf den Karten in Reihenfolge der Auswahl (Korrektur oder Dateiname).
    pub namen: Vec<String>,
    pub hinweise: Vec<job::ZeichenHinweis>,
    /// Zeichen je Seite (Spalten x Zeilen des Rasters).
    pub pro_seite: usize,
    pub spalten: usize,
    pub zeilen: usize,
}

pub fn spiel_vorschau(
    art: Spielart,
    zeichen: &[SpielZeichen],
    config: &DruckConfig,
    seite: usize,
    dpi: f64,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> BefehlErgebnis<SpielVorschauAntwort> {
    let spiel = Spiel::vorbereiten(art, zeichen, config, fonts, cache).map_err(fehler)?;
    let seite = seite.min(spiel.plan().len().saturating_sub(1));
    let png = spiel
        .vorschau_png(seite, fonts, dpi.clamp(SPIEL_VORSCHAU_DPI.0, SPIEL_VORSCHAU_DPI.1))
        .map_err(fehler)?;
    Ok(SpielVorschauAntwort {
        bild: data_url(&png),
        seiten: spiel.plan().iter().map(|s| s.beschriftung()).collect(),
        namen: spiel.namen().to_vec(),
        hinweise: spiel.hinweise().to_vec(),
        pro_seite: spiel.layout().pro_seite(),
        spalten: spiel.layout().spalten,
        zeilen: spiel.layout().zeilen,
    })
}

/// Massblatt-Vorschau: ganze Seite als Bild und ihre Groesse in mm.
#[derive(Serialize)]
pub struct MassblattAntwort {
    pub bild: String,
    pub breite_mm: f64,
    pub hoehe_mm: f64,
}

pub fn massblatt_vorschau(
    zeichen: &ZeichenSpec,
    config: &DruckConfig,
    dpi: f64,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> BefehlErgebnis<MassblattAntwort> {
    let (k, m) = job::massblatt_fuer(zeichen, config, fonts, cache).map_err(fehler)?;
    let png = massblatt::png(&m, &k, fonts, dpi.clamp(MASSBLATT_DPI.0, MASSBLATT_DPI.1)).map_err(fehler)?;
    Ok(MassblattAntwort { bild: data_url(&png), breite_mm: m.seite_w_mm, hoehe_mm: m.seite_h_mm })
}

/// Welche Seiten einer Uebersicht die Vorschau zeigt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UebersichtTeil {
    Blaetter,
    Beschriftungen,
}

/// Vorschau einer Seite der Uebersicht samt Hinweisen zu allen Seiten.
#[derive(Serialize)]
pub struct UebersichtVorschau {
    /// PNG als Data-URL.
    pub bild: String,
    /// Anzahl Seiten des gewaehlten Teils.
    pub seiten: usize,
    pub breite_mm: f64,
    pub hoehe_mm: f64,
    pub hinweise: Vec<job::ZeichenHinweis>,
}

pub fn uebersicht_vorschau(
    u: &Uebersicht,
    suche: &Vorlagensuche,
    teil: UebersichtTeil,
    seite: usize,
    dpi: f64,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> BefehlErgebnis<UebersichtVorschau> {
    let aufbau = Aufbau::neu(u, suche, fonts, cache).map_err(fehler)?;
    let seiten = match teil {
        UebersichtTeil::Blaetter => &aufbau.blaetter,
        UebersichtTeil::Beschriftungen => &aufbau.beschriftungen,
    };
    let s = seiten.get(seite).or(seiten.last()).ok_or("Die Übersicht hat keine Seiten")?;
    let png = s.png(fonts, dpi.clamp(UEBERSICHT_DPI.0, UEBERSICHT_DPI.1)).map_err(fehler)?;
    Ok(UebersichtVorschau {
        bild: data_url(&png),
        seiten: seiten.len(),
        breite_mm: s.breite_mm,
        hoehe_mm: s.hoehe_mm,
        hinweise: aufbau.hinweise,
    })
}

/// Sucht die Grafiken aller Zeichen einer Uebersicht (gefunden oder fehlend).
pub fn uebersicht_pruefen(u: &Uebersicht, suche: &Vorlagensuche) -> Vec<GrafikStatus> {
    uebersicht::pruefe_grafiken(u, suche)
}

/// Schriften-Check eines Vorlagenordners samt Text zum Speichern.
#[derive(Serialize)]
pub struct SchriftBerichtAntwort {
    #[serde(flatten)]
    pub bericht: tz_core::schriftcheck::SchriftBericht,
    pub text: String,
}

/// Prueft, welche Schriften die Vorlagen unter `ordner` verwenden und welche fehlen.
pub fn schriften_bericht(ordner: &Path, fonts: &Fonts) -> BefehlErgebnis<SchriftBerichtAntwort> {
    let bericht = tz_core::schriftcheck::pruefe(ordner, fonts).map_err(fehler)?;
    let text = tz_core::schriftcheck::text(&bericht);
    Ok(SchriftBerichtAntwort { bericht, text })
}

/// Ergebnis des Schriften-Exports (nur Desktop-App).
#[derive(Serialize)]
pub struct SchriftExportAntwort {
    pub dateien: usize,
    pub ordner: PathBuf,
}

/// Kopiert die Dateien der verwendeten, vorhandenen Schriften nach `ziel` (mit Bericht).
pub fn schriften_exportieren(
    ordner: &Path,
    ziel: &Path,
    fonts: &Fonts,
) -> BefehlErgebnis<SchriftExportAntwort> {
    let bericht = tz_core::schriftcheck::pruefe(ordner, fonts).map_err(fehler)?;
    let dateien = tz_core::schriftcheck::exportiere(&bericht, ziel).map_err(fehler)?;
    Ok(SchriftExportAntwort { dateien: dateien.len(), ordner: ziel.to_path_buf() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn einstellungen_ueberstehen_speichern_und_laden() {
        let dir = std::env::temp_dir().join(format!("tz-befehle-test-{}", std::process::id()));
        let pfad = dir.join(EINSTELLUNGEN_DATEI);
        assert!(einstellungen_laden(&pfad).touren_gesehen.is_empty(), "fehlende Datei = Werkseinstellungen");
        let e = AppEinstellungen { touren_gesehen: vec!["projekt".into()], ..Default::default() };
        einstellungen_speichern(&pfad, &e).unwrap();
        assert_eq!(einstellungen_laden(&pfad).touren_gesehen, ["projekt"]);
        // Datei einer aelteren Version: unbekanntes Feld stoert nicht, alle Touren gelten als neu
        std::fs::write(&pfad, r#"{"standard_modus":"ruf","tour_gesehen":true}"#).unwrap();
        let alt = einstellungen_laden(&pfad);
        assert_eq!(alt.standard_modus, Modus::Ruf);
        assert!(alt.touren_gesehen.is_empty());
        std::fs::write(&pfad, "kein json").unwrap();
        assert!(einstellungen_laden(&pfad).touren_gesehen.is_empty(), "unlesbar = Werkseinstellungen");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn spiel_raster_liefert_standard() {
        let r = spiel_raster(Spielart::Bingo, &DruckConfig::default(), 0).unwrap();
        assert_eq!(r.standard_anzahl, 48);
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["spalten"], 5, "Raster flach in der Antwort");
    }
}
