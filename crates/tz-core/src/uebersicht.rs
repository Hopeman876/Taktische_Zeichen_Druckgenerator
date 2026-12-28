//! Uebersichtsblaetter und seitliche Beschriftungen fuer Sortierkoffer.
//!
//! Eine [`Uebersicht`] besteht aus **Projekten** (Zeichen samt der Druckeinstellungen, mit denen
//! sie gedruckt wurden) und **Koffern**. Jeder Koffer hat ein Raster aus Zellen, in denen Zeichen
//! oder freier Text stehen; daraus entsteht je Koffer eine Seite in DIN A4, A5 oder A6. Die
//! Beschriftungen (Ueberschrift, Nummer, Eigentuemer, Logo) liegen zum Ausschneiden auf DIN A4.
//!
//! Die Grafiken stecken nicht in der Datei, nur ihre Pfade. [`Vorlagensuche`] findet sie wieder:
//! erst am gespeicherten Pfad, dann ueber Kategorie und Name im Vorlagenordner. Fehlt eine Grafik,
//! steht an ihrer Stelle ein deutlicher Hinweis; der Export laeuft trotzdem.
//!
//! PDF und Vorschau nutzen dieselben Seiten ([`Seite`]). Ein Zeichen erscheint entweder nur als
//! Grafik oder "wie exportiert": als verkleinerte Komposition mit den Einstellungen des Projekts.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use base64::Engine;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::compose::{
    ComposeOptionen, Hinweis, HinweisArt, Komposition, Platzierung, ZeichenSpec, MIN_RASTER_DPI,
};
use crate::config::{DruckConfig, Layout};
use crate::error::{Error, Result};
use crate::export::bogen::{A4_KURZ_MM, A4_LANG_MM};
use crate::export::pdf::{PdfDokument, PdfOptionen, SeitenElement};
use crate::export::raster;
use crate::fonts::{FontFace, Fonts};
use crate::geometry::Rect;
use crate::grafik::{self, Grafik};
use crate::job::{
    eindeutiger_ordner, komponiere, schreibe_bericht, ExportBericht, Fortschritt, GrafikCache,
    ZeichenHinweis, PROGRAMM, VERSION,
};
use crate::katalog::{self, Kategorie, VorlageFormat, VorlageRef, ERLAUBTE_ENDUNGEN};
use crate::svg::{Anker, Rgb, SvgBuilder};
use crate::units::{mm_to_px, pt_to_mm, MM_PER_INCH};

/// Hoechstwerte des Rasters und der Anzahl Koffer.
pub const MAX_SPALTEN: usize = 15;
pub const MAX_ZEILEN: usize = 20;
pub const MAX_KOFFER: usize = 100;
/// Hoechstzahl gleicher Beschriftungen je Koffer.
pub const MAX_BESCHRIFTUNGEN: usize = 20;
/// Erlaubte Schriftgroessen (min, max) in pt.
pub const SCHRIFT_PT: (f64, f64) = (4.0, 80.0);
/// Kleinste Beschriftung (Breite, Hoehe) in mm.
pub const MIN_BESCHRIFTUNG_MM: (f64, f64) = (20.0, 10.0);

/// Hinweistext anstelle einer fehlenden Grafik.
pub const GRAFIK_FEHLT: &str = "Grafik fehlt. Bitte prüfen!";
/// Kennung, Version und Endung der Uebersichtsdatei.
pub const SESSION_FORMAT: &str = "tzdg-uebersicht";
pub const SESSION_VERSION: u32 = 1;
pub const SESSION_ENDUNG: &str = ".tzdg-uebersicht.json";

/// Schrittweite beim Verkleinern zu langer Texte in pt.
const VERKLEINERUNG_SCHRITT_PT: f64 = 0.5;
/// Zeilenabstand im Verhaeltnis zur Schriftgroesse.
const ZEILENABSTAND: f64 = 1.15;
/// Innenabstand einer Zelle und Abstand zwischen Zeichen und Beschriftung in mm.
const ZELLE_INNEN_MM: f64 = 0.8;
/// Hoechstanteil der Beschriftung an der Hoehe einer Zelle mit Zeichen.
const TEXT_ANTEIL_MAX: f64 = 0.5;
/// Linien: Raster, Rahmen einer fehlenden Grafik, Schnittkante der Beschriftungen (mm).
const RASTER_LINIE_MM: f64 = 0.25;
const FEHLT_LINIE_MM: f64 = 0.7;
const SCHNITT_LINIE_MM: f64 = 0.2;
const SCHNITT_STRICH_MM: f64 = 1.5;
const FEHLT_ROT: Rgb = Rgb(180, 35, 24);
const LINIE: Rgb = Rgb(34, 34, 34);
/// Schriftgroesse des Hinweises auf eine fehlende Grafik in pt (wird bei Bedarf kleiner).
const FEHLT_PT: f64 = 9.0;
/// Abstand zwischen den Teilen der Kopfzeile bzw. einer Beschriftung in mm.
const TEILE_ABSTAND_MM: f64 = 3.0;
/// Schriftgroessen von Nummer und Eigentuemer auf einem A4-Blatt in pt.
const NUMMER_PT: f64 = 12.5;
const EIGENTUEMER_PT: f64 = 10.0;
/// Hoechstanteil des Blocks aus Nummer und Eigentuemer an der Breite der Kopfzeile.
const NUMMER_ANTEIL: f64 = 0.4;

/// Seitenrand der Beschriftungsboegen in mm.
const BOGEN_RAND_MM: f64 = 10.0;
/// Beschriftung: Logo hoechstens so hoch (Anteil der Hoehe, mm) und breit (Anteil der Breite).
const LABEL_LOGO_HOEHE: (f64, f64) = (0.75, 25.0);
const LABEL_LOGO_BREITE: f64 = 0.25;
/// Beschriftung: Schrift der Nummer und des Eigentuemers im Verhaeltnis zur Ueberschrift.
const LABEL_NUMMER: f64 = 0.8;
const LABEL_EIGENTUEMER: f64 = 0.5;
/// Hoechstanteil der Nummer an der Breite und des Eigentuemers an der Hoehe einer Beschriftung.
const LABEL_NUMMER_ANTEIL: f64 = 0.35;
const LABEL_EIGENTUEMER_ANTEIL: f64 = 0.35;
/// Innenabstand oben und unten auf einer Beschriftung in mm.
const LABEL_INNEN_MM: f64 = 1.5;
/// Schritte der Fortschrittsmeldung beim Export: Seiten, Blaetter, Beschriftungen, Dateien.
const EXPORT_SCHRITTE: usize = 4;

/// Papierformat eines Blatts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlattFormat {
    #[default]
    A4,
    A5,
    A6,
}

/// Masse eines Papierformats fuer das Uebersichtsblatt (mm, Hochformat).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BlattMasse {
    pub format: BlattFormat,
    pub breite_mm: f64,
    pub hoehe_mm: f64,
    /// Seitenrand rundum.
    pub rand_mm: f64,
    /// Hoehe der Kopfzeile ueber dem Raster.
    pub kopf_mm: f64,
    /// Platz fuer das Logo in der Kopfzeile (Breite, Hoehe).
    pub logo_mm: (f64, f64),
    /// Schriftgroesse von Nummer und Eigentuemer im Verhaeltnis zu A4.
    pub schrift_faktor: f64,
}

impl BlattFormat {
    pub const ALLE: [BlattFormat; 3] = [BlattFormat::A4, BlattFormat::A5, BlattFormat::A6];

    pub fn masse(self) -> BlattMasse {
        let (breite_mm, hoehe_mm, rand_mm, kopf_mm, logo_mm, schrift_faktor) = match self {
            BlattFormat::A4 => (A4_KURZ_MM, A4_LANG_MM, 10.0, 22.0, (30.0, 18.0), 1.0),
            BlattFormat::A5 => (148.0, 210.0, 6.0, 17.0, (22.5, 14.0), 0.75),
            BlattFormat::A6 => (105.0, 148.0, 6.0, 13.0, (16.5, 10.5), 0.6),
        };
        BlattMasse { format: self, breite_mm, hoehe_mm, rand_mm, kopf_mm, logo_mm, schrift_faktor }
    }
}

/// Wie ein Zeichen auf dem Blatt erscheint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Darstellung {
    /// Nur die Grafik der Vorlage.
    #[default]
    Grafik,
    /// Verkleinertes Abbild des gedruckten Schilds mit Text und Linien.
    Exportiert,
    /// Wie [`Darstellung::Grafik`]; den Dateinamen setzt die Oberflaeche als aenderbaren Text der Zelle.
    Dateiname,
}

/// Anordnung von Logo und Text auf einer seitlichen Beschriftung. Eine Nummer steht immer rechts,
/// bei [`LabelLayout::LogoRechts`] links vom Logo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelLayout {
    /// Logo links, Text linksbuendig daneben.
    #[default]
    LogoLinks,
    /// Logo links, Text mittig auf der Beschriftung.
    Zentriert,
    /// Text linksbuendig, Logo rechts.
    LogoRechts,
}

/// Woher die Zeichen einer Gruppe stammen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Herkunft {
    #[default]
    Projekt,
    /// Projekt wurde entfernt, seine platzierten Zeichen bleiben.
    Entfernt,
    /// Ohne Projekt aus den Vorlagen ergaenzt.
    Vorlagen,
}

/// Zeichen zur Auswahl. `id` ist in der ganzen Uebersicht eindeutig.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UebersichtZeichen {
    pub id: String,
    pub name: String,
    /// Kategorie-Pfad relativ zum Vorlagenordner ("/"-getrennt).
    pub kategorie: String,
    /// In der Auswahlliste ausgeblendet, solange es nicht platziert ist (nur fuer die Oberflaeche).
    pub ausgeblendet: bool,
    #[serde(flatten)]
    pub spec: ZeichenSpec,
}

/// Projekt mit den Druckeinstellungen, mit denen es gespeichert wurde.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UebersichtProjekt {
    pub id: String,
    pub name: String,
    pub herkunft: Herkunft,
    pub config: DruckConfig,
    pub zeichen: Vec<UebersichtZeichen>,
}

/// Belegte (oder verbundene) Zelle. `zeile`/`spalte` ab 0, linke obere Ecke.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zelle {
    pub zeile: usize,
    pub spalte: usize,
    pub zeilen: usize,
    pub spalten: usize,
    /// Id des Zeichens; `None` = nur Text (oder leere verbundene Zelle).
    pub zeichen: Option<String>,
    /// Abweichende Darstellung (`None` = wie das Blatt).
    pub darstellung: Option<Darstellung>,
    /// Freier Text bzw. Beschriftung unter dem Zeichen.
    pub text: String,
    /// Schriftart (`None` = Schrift der Uebersicht).
    pub schrift: Option<String>,
    pub schrift_pt: f64,
    pub farbe: String,
    pub fett: bool,
}

impl Default for Zelle {
    fn default() -> Self {
        Self {
            zeile: 0,
            spalte: 0,
            zeilen: 1,
            spalten: 1,
            zeichen: None,
            darstellung: None,
            text: String::new(),
            schrift: None,
            schrift_pt: 9.0,
            farbe: "#111111".into(),
            fett: false,
        }
    }
}

/// Ein Koffer: Uebersichtsblatt und Texte der seitlichen Beschriftung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Koffer {
    pub ueberschrift: String,
    pub ueberschrift_pt: f64,
    pub ueberschrift_farbe: String,
    /// Eigene Nummer; leer = "Koffer X von Y".
    pub nummer: String,
    /// Nummer in der Kopfzeile des Uebersichtsblatts zeigen.
    pub nummer_zeigen: bool,
    pub format: BlattFormat,
    pub querformat: bool,
    pub spalten: usize,
    pub zeilen: usize,
    /// S2-Schilder und Zeichen aus den Vorlagen.
    pub darstellung: Darstellung,
    /// S1-Doppelschilder.
    pub darstellung_s1: Darstellung,
    pub logo_zeigen: bool,
    pub eigentuemer_zeigen: bool,
    pub zellen: Vec<Zelle>,
}

impl Default for Koffer {
    fn default() -> Self {
        Self {
            ueberschrift: String::new(),
            ueberschrift_pt: 22.0,
            ueberschrift_farbe: "#14337a".into(),
            nummer: String::new(),
            nummer_zeigen: true,
            format: BlattFormat::A4,
            querformat: true,
            spalten: 7,
            zeilen: 6,
            darstellung: Darstellung::Grafik,
            darstellung_s1: Darstellung::Exportiert,
            logo_zeigen: true,
            eigentuemer_zeigen: true,
            zellen: Vec::new(),
        }
    }
}

/// Seitliche Beschriftungen (fuer alle Koffer gleich gross).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Beschriftung {
    pub breite_mm: f64,
    pub hoehe_mm: f64,
    /// Stueck je Koffer.
    pub anzahl: usize,
    /// Abstand zwischen zwei Beschriftungen auf dem Bogen.
    pub abstand_mm: f64,
    pub schrift_pt: f64,
    pub layout: LabelLayout,
    pub nummer_zeigen: bool,
    pub logo_zeigen: bool,
    pub eigentuemer_zeigen: bool,
}

impl Default for Beschriftung {
    fn default() -> Self {
        Self {
            breite_mm: 150.0,
            hoehe_mm: 30.0,
            anzahl: 2,
            abstand_mm: 5.0,
            schrift_pt: 18.0,
            layout: LabelLayout::default(),
            nummer_zeigen: true,
            logo_zeigen: true,
            eigentuemer_zeigen: true,
        }
    }
}

/// Uebersicht aller Koffer (Inhalt der Uebersichtsdatei).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Uebersicht {
    /// "Koffer" oder "Box" in der automatischen Nummer.
    pub bezeichnung: String,
    pub eigentuemer: String,
    /// Logo als Data-URL (PNG, JPG oder SVG).
    pub logo: Option<String>,
    /// Schrift von Kopfzeile, Beschriftungen und Zellen ohne eigene Schrift.
    pub schrift: String,
    pub projekte: Vec<UebersichtProjekt>,
    pub koffer: Vec<Koffer>,
    pub beschriftung: Beschriftung,
}

impl Default for Uebersicht {
    fn default() -> Self {
        Self {
            bezeichnung: "Koffer".into(),
            eigentuemer: String::new(),
            logo: None,
            schrift: DruckConfig::default().text.font_family,
            projekte: Vec::new(),
            koffer: vec![Koffer::default()],
            beschriftung: Beschriftung::default(),
        }
    }
}

/// Vorgaben und Grenzen fuer die Oberflaeche (Teil von `app_info`).
#[derive(Debug, Clone, Serialize)]
pub struct UebersichtInfo {
    pub standard: Uebersicht,
    pub standard_zelle: Zelle,
    pub formate: Vec<BlattMasse>,
    pub max_spalten: usize,
    pub max_zeilen: usize,
    pub max_koffer: usize,
    pub max_beschriftungen: usize,
    pub schrift_pt: (f64, f64),
    pub min_beschriftung_mm: (f64, f64),
    pub zelle_innen_mm: f64,
    pub grafik_fehlt: &'static str,
    pub session_format: &'static str,
    pub session_version: u32,
    pub session_endung: &'static str,
}

impl UebersichtInfo {
    pub fn neu() -> Self {
        Self {
            standard: Uebersicht::default(),
            standard_zelle: Zelle::default(),
            formate: BlattFormat::ALLE.iter().map(|f| f.masse()).collect(),
            max_spalten: MAX_SPALTEN,
            max_zeilen: MAX_ZEILEN,
            max_koffer: MAX_KOFFER,
            max_beschriftungen: MAX_BESCHRIFTUNGEN,
            schrift_pt: SCHRIFT_PT,
            min_beschriftung_mm: MIN_BESCHRIFTUNG_MM,
            zelle_innen_mm: ZELLE_INNEN_MM,
            grafik_fehlt: GRAFIK_FEHLT,
            session_format: SESSION_FORMAT,
            session_version: SESSION_VERSION,
            session_endung: SESSION_ENDUNG,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Pruefung und Geometrie
// ---------------------------------------------------------------------------------------------

/// Raster eines Blatts auf der Seite (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlattGeometrie {
    pub seite_w: f64,
    pub seite_h: f64,
    /// Kopfzeile mit Ueberschrift, Nummer, Eigentuemer und Logo.
    pub kopf: Rect,
    /// Alle Zellen zusammen.
    pub raster: Rect,
    pub zelle_w: f64,
    pub zelle_h: f64,
}

impl Koffer {
    pub fn geometrie(&self) -> BlattGeometrie {
        let m = self.format.masse();
        let (seite_w, seite_h) =
            if self.querformat { (m.hoehe_mm, m.breite_mm) } else { (m.breite_mm, m.hoehe_mm) };
        let breite = seite_w - 2.0 * m.rand_mm;
        let raster =
            Rect::new(m.rand_mm, m.rand_mm + m.kopf_mm, breite, seite_h - 2.0 * m.rand_mm - m.kopf_mm);
        // Die Kopfzeile nutzt einen Teil des oberen Rands und haelt Abstand zum Raster
        let kopf_oben = m.rand_mm * 0.7;
        BlattGeometrie {
            seite_w,
            seite_h,
            kopf: Rect::new(m.rand_mm, kopf_oben, breite, raster.y - ZELLE_INNEN_MM - kopf_oben),
            raster,
            zelle_w: raster.w / self.spalten as f64,
            zelle_h: raster.h / self.zeilen as f64,
        }
    }

    fn pruefe(&self, nr: usize, layouts: &HashMap<&str, Layout>) -> Vec<String> {
        let mut fehler = Vec::new();
        if !(1..=MAX_SPALTEN).contains(&self.spalten) || !(1..=MAX_ZEILEN).contains(&self.zeilen) {
            // Ohne gueltiges Raster lassen sich die Zellen nicht pruefen
            return vec![format!(
                "Blatt {nr}: Das Raster muss 1 bis {MAX_SPALTEN} Spalten und 1 bis {MAX_ZEILEN} Zeilen haben"
            )];
        }
        if !schrift_ok(self.ueberschrift_pt) {
            fehler.push(format!("Blatt {nr}: Schriftgröße der Überschrift ungültig"));
        }
        if Rgb::aus_hex(&self.ueberschrift_farbe).is_none() {
            fehler.push(format!("Blatt {nr}: Farbe der Überschrift ungültig"));
        }
        let mut belegt = HashSet::new();
        for z in &self.zellen {
            let ort = z.ort(nr);
            let passt = |start: usize, n: usize, max: usize| n >= 1 && start < max && n <= max - start;
            if !passt(z.zeile, z.zeilen, self.zeilen) || !passt(z.spalte, z.spalten, self.spalten) {
                fehler.push(format!("{ort}: liegt außerhalb des Rasters"));
                continue;
            }
            let frei = (z.zeile..z.zeile + z.zeilen)
                .flat_map(|r| (z.spalte..z.spalte + z.spalten).map(move |s| (r, s)))
                .all(|p| belegt.insert(p));
            if !frei {
                fehler.push(format!("{ort}: Zelle ist doppelt belegt"));
            }
            if let Some(id) = &z.zeichen {
                match layouts.get(id.as_str()) {
                    None => fehler.push(format!("{ort}: Zeichen „{id}“ ist nicht in der Übersicht")),
                    Some(Layout::S1) if z.spalten < 2 => {
                        fehler.push(format!("{ort}: Ein S1-Schild braucht zwei Zellen nebeneinander"))
                    }
                    Some(_) => {}
                }
            }
            if !schrift_ok(z.schrift_pt) {
                fehler.push(format!("{ort}: Schriftgröße ungültig"));
            }
            if Rgb::aus_hex(&z.farbe).is_none() {
                fehler.push(format!("{ort}: Farbe ungültig"));
            }
        }
        fehler
    }
}

impl Zelle {
    /// Lage fuer Meldungen, Spalten und Zeilen ab 1 gezaehlt.
    fn ort(&self, blatt: usize) -> String {
        format!("Blatt {blatt}, Spalte {}, Zeile {}", self.spalte + 1, self.zeile + 1)
    }
}

fn schrift_ok(pt: f64) -> bool {
    (SCHRIFT_PT.0..=SCHRIFT_PT.1).contains(&pt)
}

/// Raster der Beschriftungen auf DIN A4.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeschriftungsBogen {
    pub seite_w: f64,
    pub seite_h: f64,
    pub spalten: usize,
    pub zeilen: usize,
}

impl Beschriftung {
    fn pruefe(&self) -> Vec<String> {
        let mut fehler = Vec::new();
        if !(1..=MAX_BESCHRIFTUNGEN).contains(&self.anzahl) {
            fehler.push(format!("Beschriftungen: 1 bis {MAX_BESCHRIFTUNGEN} Stück je Koffer möglich"));
        }
        if !schrift_ok(self.schrift_pt) {
            fehler.push("Beschriftungen: Schriftgröße ungültig".into());
        }
        if !(0.0..=A4_KURZ_MM).contains(&self.abstand_mm) {
            fehler.push("Beschriftungen: Abstand ungültig".into());
        }
        if self.breite_mm < MIN_BESCHRIFTUNG_MM.0 || self.hoehe_mm < MIN_BESCHRIFTUNG_MM.1 {
            fehler.push(format!(
                "Beschriftungen: mindestens {} × {} mm",
                MIN_BESCHRIFTUNG_MM.0, MIN_BESCHRIFTUNG_MM.1
            ));
        }
        if fehler.is_empty() && self.bogen().is_none() {
            fehler.push(format!(
                "Beschriftungen: {} × {} mm passen mit {BOGEN_RAND_MM} mm Rand nicht auf DIN A4",
                self.breite_mm, self.hoehe_mm
            ));
        }
        fehler
    }

    /// Hoch- oder Querformat, je nachdem, wo mehr Beschriftungen passen. `None` = zu gross.
    pub fn bogen(&self) -> Option<BeschriftungsBogen> {
        let passt = |platz: f64, groesse: f64| {
            ((platz - 2.0 * BOGEN_RAND_MM + self.abstand_mm) / (groesse + self.abstand_mm) + 1e-9).floor()
                as usize
        };
        let raster = |seite_w: f64, seite_h: f64| BeschriftungsBogen {
            seite_w,
            seite_h,
            spalten: passt(seite_w, self.breite_mm),
            zeilen: passt(seite_h, self.hoehe_mm),
        };
        let (hoch, quer) = (raster(A4_KURZ_MM, A4_LANG_MM), raster(A4_LANG_MM, A4_KURZ_MM));
        let anzahl = |b: &BeschriftungsBogen| b.spalten * b.zeilen;
        let b = if anzahl(&quer) > anzahl(&hoch) { quer } else { hoch };
        (anzahl(&b) > 0).then_some(b)
    }
}

impl Uebersicht {
    /// Prueft Raster, Zellen und Masse; leere Liste = alles in Ordnung.
    pub fn pruefe(&self) -> Vec<String> {
        let mut fehler = Vec::new();
        if self.koffer.is_empty() || self.koffer.len() > MAX_KOFFER {
            fehler.push(format!("Es sind 1 bis {MAX_KOFFER} Koffer möglich"));
        }
        let mut layouts = HashMap::new();
        for p in &self.projekte {
            for z in &p.zeichen {
                if layouts.insert(z.id.as_str(), p.config.layout).is_some() {
                    fehler.push(format!("Zeichen „{}“ ist doppelt vorhanden", z.id));
                }
            }
        }
        for (i, k) in self.koffer.iter().enumerate() {
            fehler.extend(k.pruefe(i + 1, &layouts));
        }
        fehler.extend(self.beschriftung.pruefe());
        fehler
    }

    fn validiert(&self) -> Result<()> {
        let fehler = self.pruefe();
        if fehler.is_empty() {
            Ok(())
        } else {
            Err(Error::Config(fehler.join("; ")))
        }
    }

    /// Nummer eines Koffers: eigene Angabe oder "Koffer X von Y".
    pub fn nummer(&self, index: usize) -> String {
        match self.koffer.get(index).map(|k| k.nummer.trim()) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => format!("{} {} von {}", self.bezeichnung, index + 1, self.koffer.len()),
        }
    }

    fn zeichen_mit_config(&self) -> impl Iterator<Item = (&UebersichtZeichen, &DruckConfig)> {
        self.projekte.iter().flat_map(|p| p.zeichen.iter().map(move |z| (z, &p.config)))
    }
}

// ---------------------------------------------------------------------------------------------
// Grafiken wiederfinden
// ---------------------------------------------------------------------------------------------

/// Sucht die Grafik eines Zeichens.
#[derive(Debug, Clone)]
pub struct Vorlagensuche {
    /// Aktueller Vorlagenordner.
    pub ordner: PathBuf,
    /// Weitere Ordner, in denen gespeicherte Pfade liegen duerfen (Beispielzeichen).
    pub weitere: Vec<PathBuf>,
    /// Gespeicherte Pfade ausserhalb der Ordner ignorieren (Web-App: nie fremde Dateien lesen).
    pub nur_in_ordnern: bool,
}

impl Vorlagensuche {
    /// Vorhandene Datei zu einem gespeicherten Pfad, sonst ueber Kategorie und Name.
    pub fn finde(&self, pfad: &Path, kategorie: &str, name: &str) -> Option<PathBuf> {
        self.am_pfad(pfad).or_else(|| self.ueber_namen(pfad, kategorie, name))
    }

    fn am_pfad(&self, pfad: &Path) -> Option<PathBuf> {
        if !pfad.is_absolute() || !pfad.is_file() {
            return None;
        }
        let erlaubt = !self.nur_in_ordnern
            || std::iter::once(&self.ordner).chain(&self.weitere).any(|o| liegt_in(o, pfad));
        erlaubt.then(|| pfad.to_path_buf())
    }

    fn ueber_namen(&self, pfad: &Path, kategorie: &str, name: &str) -> Option<PathBuf> {
        let nur_name = |t: &str| {
            let mut teile = Path::new(t).components();
            matches!((teile.next(), teile.next()), (Some(Component::Normal(_)), None))
        };
        if !nur_name(name) || name.contains('\\') {
            return None;
        }
        let mut ordner = self.ordner.clone();
        for teil in kategorie.split(['/', '\\']).filter(|t| !t.is_empty()) {
            if !nur_name(teil) {
                return None;
            }
            ordner.push(teil);
        }
        // Gleiches Format zuerst. Der Pfad kann von einem anderen Betriebssystem stammen.
        let text = pfad.to_string_lossy().to_lowercase();
        let bisher = text.rsplit('.').next().filter(|e| ERLAUBTE_ENDUNGEN.contains(e));
        let gefunden = bisher
            .into_iter()
            .chain(ERLAUBTE_ENDUNGEN)
            .flat_map(|e| [format!("{name}.{e}"), format!("{name}.{}", e.to_uppercase())])
            .map(|datei| ordner.join(datei))
            .find(|p| p.is_file() && liegt_in(&self.ordner, p));
        gefunden
    }
}

/// Angaben, mit denen Projekt- und Set-Dateien auf eine Vorlage verweisen.
#[derive(Debug, Clone, Deserialize)]
pub struct GesuchteVorlage {
    /// Gespeicherter Pfad, auch von einem anderen Rechner (dann zaehlt nur seine Endung).
    pub pfad: PathBuf,
    /// Kategorie-Pfad relativ zum Vorlagenordner.
    #[serde(default)]
    pub kategorie: String,
    /// Dateiname ohne Endung.
    pub name: String,
}

impl Vorlagensuche {
    /// Wie [`Self::finde`] fuer viele Vorlagen. Was so nicht zu finden ist, wird zuletzt allein ueber
    /// den Namen gesucht, sofern er im Vorlagenordner eindeutig ist (Datei liegt in anderer Kategorie).
    pub fn finde_alle(&self, gesucht: &[GesuchteVorlage]) -> Vec<Option<PathBuf>> {
        let mut nach_namen: Option<HashMap<String, Vec<PathBuf>>> = None;
        gesucht
            .iter()
            .map(|g| {
                self.finde(&g.pfad, &g.kategorie, &g.name).or_else(|| {
                    // Den Ordner nur einlesen, wenn wirklich etwas fehlt
                    let index = nach_namen.get_or_insert_with(|| self.namensverzeichnis());
                    eindeutige(index.get(&g.name)?, &g.pfad)
                })
            })
            .collect()
    }

    fn namensverzeichnis(&self) -> HashMap<String, Vec<PathBuf>> {
        fn sammle(k: Kategorie, ziel: &mut HashMap<String, Vec<PathBuf>>) {
            for v in k.vorlagen {
                if let VorlageRef::Datei { pfad } = v.vorlage {
                    ziel.entry(v.name).or_default().push(pfad);
                }
            }
            k.unterkategorien.into_iter().for_each(|u| sammle(u, ziel));
        }
        let mut ziel = HashMap::new();
        match katalog::scan(&self.ordner) {
            Ok(k) => sammle(k, &mut ziel),
            Err(e) => log::warn!("Vorlagen nicht ueber den Namen gesucht: {e}"),
        }
        ziel
    }
}

/// Die einzige Datei bzw. die einzige mit derselben Endung wie `bisher`.
fn eindeutige(dateien: &[PathBuf], bisher: &Path) -> Option<PathBuf> {
    if let [eine] = dateien {
        return Some(eine.clone());
    }
    let endung = |p: &Path| p.to_string_lossy().rsplit('.').next().map(str::to_lowercase);
    let mut gleiche = dateien.iter().filter(|p| endung(p) == endung(bisher));
    match (gleiche.next(), gleiche.next()) {
        (Some(eine), None) => Some(eine.clone()),
        _ => None,
    }
}

/// Liegt die Datei (aufgeloest, ohne Links) in `ordner`?
fn liegt_in(ordner: &Path, pfad: &Path) -> bool {
    match (ordner.canonicalize(), pfad.canonicalize()) {
        (Ok(o), Ok(p)) => p.starts_with(o),
        _ => false,
    }
}

/// Ergebnis der Suche nach der Grafik eines Zeichens.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GrafikStatus {
    pub id: String,
    /// Gefundene Datei; `None` bei Blanko-Zeichen und fehlenden Grafiken.
    pub pfad: Option<PathBuf>,
    pub fehlt: bool,
}

/// Sucht die Grafiken aller Zeichen der Uebersicht.
pub fn pruefe_grafiken(u: &Uebersicht, suche: &Vorlagensuche) -> Vec<GrafikStatus> {
    u.zeichen_mit_config()
        .map(|(z, _)| match &z.spec.vorlage {
            VorlageRef::Blanko { .. } => GrafikStatus { id: z.id.clone(), pfad: None, fehlt: false },
            VorlageRef::Datei { pfad } => {
                let gefunden = suche.finde(pfad, &z.kategorie, &z.name);
                GrafikStatus { id: z.id.clone(), fehlt: gefunden.is_none(), pfad: gefunden }
            }
        })
        .collect()
}

/// Liest ein Logo aus einer Data-URL (`data:image/png;base64,...`).
fn lade_logo(url: &str, fonts: &Fonts) -> Result<Arc<Grafik>> {
    const FORMATE: [(&str, VorlageFormat); 3] = [
        ("data:image/png;base64,", VorlageFormat::Png),
        ("data:image/jpeg;base64,", VorlageFormat::Jpg),
        ("data:image/svg+xml;base64,", VorlageFormat::Svg),
    ];
    let (format, daten) = FORMATE
        .iter()
        .find_map(|(kopf, f)| url.strip_prefix(kopf).map(|d| (*f, d)))
        .ok_or_else(|| Error::Config("Das Logo muss eine PNG-, JPG- oder SVG-Datei sein".into()))?;
    let daten = base64::engine::general_purpose::STANDARD
        .decode(daten)
        .map_err(|e| Error::Config(format!("Logo nicht lesbar: {e}")))?;
    grafik::lade_daten(daten, format, "Logo", fonts)
}

// ---------------------------------------------------------------------------------------------
// Text einpassen
// ---------------------------------------------------------------------------------------------

/// Schriften, je Familie und Schnitt nur einmal geladen.
struct Schriften<'a> {
    fonts: &'a Fonts,
    geladen: HashMap<(String, bool), Arc<FontFace>>,
}

impl<'a> Schriften<'a> {
    fn hole(&mut self, familie: &str, fett: bool) -> Result<Arc<FontFace>> {
        let schluessel = (familie.to_string(), fett);
        if let Some(f) = self.geladen.get(&schluessel) {
            return Ok(f.clone());
        }
        let face = Arc::new(self.fonts.resolve_schnitt(familie, fett)?);
        self.geladen.insert(schluessel, face.clone());
        Ok(face)
    }

    /// Angeforderte Schriften, die durch eine andere ersetzt wurden: (gesucht, verwendet).
    fn ersetzt(&self) -> Vec<(String, String)> {
        let mut liste: Vec<(String, String)> = self
            .geladen
            .iter()
            .filter(|(_, f)| f.ist_fallback)
            .map(|((name, _), f)| (name.clone(), f.family.clone()))
            .collect();
        liste.sort();
        liste.dedup();
        liste
    }
}

/// Umgebrochener Text mit Schriftgroesse.
#[derive(Debug, Clone, PartialEq)]
struct TextBlock {
    zeilen: Vec<String>,
    groesse_mm: f64,
    verkleinert: bool,
    /// Passt auch in der kleinsten Schrift nicht ganz, Rest abgeschnitten.
    gekuerzt: bool,
}

impl TextBlock {
    fn hoehe(&self) -> f64 {
        self.zeilen.len() as f64 * self.groesse_mm * ZEILENABSTAND
    }
}

/// Bricht Text an Leerzeichen um. Der zweite Wert sagt, ob ein Wort getrennt werden musste.
fn umbrechen(face: &FontFace, text: &str, groesse: f64, breite: f64) -> (Vec<String>, bool) {
    let passt = |t: &str| face.breite(t, groesse) <= breite;
    let mut zeilen = Vec::new();
    let mut getrennt = false;
    for absatz in text.lines() {
        let mut zeile = String::new();
        for wort in absatz.split_whitespace() {
            let probe = if zeile.is_empty() { wort.to_string() } else { format!("{zeile} {wort}") };
            if passt(&probe) {
                zeile = probe;
                continue;
            }
            if !zeile.is_empty() {
                zeilen.push(std::mem::take(&mut zeile));
            }
            for c in wort.chars() {
                zeile.push(c);
                if zeile.chars().count() > 1 && !passt(&zeile) {
                    zeile.pop();
                    zeilen.push(std::mem::replace(&mut zeile, c.to_string()));
                    getrennt = true;
                }
            }
        }
        zeilen.push(zeile);
    }
    (zeilen, getrennt)
}

/// Passt Text in ein Feld ein: umbrechen, notfalls verkleinern, zuletzt Woerter trennen.
fn einpassen(face: &FontFace, text: &str, pt: f64, breite: f64, hoehe: f64) -> TextBlock {
    let block = |pt_neu: f64, zeilen: Vec<String>| TextBlock {
        zeilen,
        groesse_mm: pt_to_mm(pt_neu),
        verkleinert: pt_neu < pt,
        gekuerzt: false,
    };
    let schritte = ((pt - SCHRIFT_PT.0).max(0.0) / VERKLEINERUNG_SCHRITT_PT).ceil() as usize;
    let groessen: Vec<f64> = (0..=schritte)
        .map(|i| (pt - i as f64 * VERKLEINERUNG_SCHRITT_PT).max(SCHRIFT_PT.0.min(pt)))
        .collect();
    for trennen in [false, true] {
        for g in &groessen {
            let (zeilen, getrennt) = umbrechen(face, text, pt_to_mm(*g), breite);
            let b = block(*g, zeilen);
            if (trennen || !getrennt) && b.hoehe() <= hoehe {
                return b;
            }
        }
    }
    let kleinste = *groessen.last().unwrap_or(&pt);
    let (mut zeilen, _) = umbrechen(face, text, pt_to_mm(kleinste), breite);
    zeilen.truncate(((hoehe / (pt_to_mm(kleinste) * ZEILENABSTAND)).floor() as usize).max(1));
    TextBlock { gekuerzt: true, ..block(kleinste, zeilen) }
}

/// Breite der laengsten Zeile in mm.
fn textbreite(b: &TextBlock, f: &FontFace) -> f64 {
    b.zeilen.iter().map(|z| f.breite(z, b.groesse_mm)).fold(0.0, f64::max)
}

/// Schreibt einen Textblock ab Oberkante `y`; `x` je nach Anker links, mittig oder rechts.
#[allow(clippy::too_many_arguments)]
fn schreibe(
    svg: &mut SvgBuilder,
    block: &TextBlock,
    face: &FontFace,
    fett: bool,
    farbe: Rgb,
    x: f64,
    y: f64,
    anker: Anker,
) {
    let s = block.groesse_mm;
    let zeile = s * ZEILENABSTAND;
    // Schrift mittig in der Zeilenhoehe
    let grundlinie = (zeile - (face.ascender + face.descender) * s) / 2.0 + face.ascender * s;
    for (i, t) in block.zeilen.iter().enumerate() {
        let gy = y + i as f64 * zeile + grundlinie;
        if fett {
            svg.text_fett(x, gy, t, &face.family, s, farbe, anker);
        } else {
            svg.text(x, gy, t, &face.family, s, farbe, anker, None);
        }
    }
}

/// Groesstes Rechteck mit dem Seitenverhaeltnis `w`:`h`, mittig in `platz`.
fn einpassen_rect(w: f64, h: f64, platz: &Rect) -> Rect {
    let s = (platz.w / w).min(platz.h / h);
    let (bw, bh) = (w * s, h * s);
    Rect::new(platz.x + (platz.w - bw) / 2.0, platz.y + (platz.h - bh) / 2.0, bw, bh)
}

// ---------------------------------------------------------------------------------------------
// Seiten
// ---------------------------------------------------------------------------------------------

/// Bild auf einer Seite.
enum Bild {
    Grafik(Platzierung),
    Zeichen { k: Arc<Komposition>, ziel: Rect },
}

/// Fertig aufgebaute Seite: Bilder und darueber Linien und Texte als SVG.
pub struct Seite {
    pub breite_mm: f64,
    pub hoehe_mm: f64,
    bilder: Vec<Bild>,
    svg: String,
}

impl Seite {
    fn elemente(&self) -> Vec<SeitenElement<'_>> {
        self.bilder
            .iter()
            .map(|b| match b {
                Bild::Grafik(p) => SeitenElement::Grafik { p },
                Bild::Zeichen { k, ziel } => SeitenElement::ZeichenSkaliert { k, ziel: *ziel },
            })
            .chain(std::iter::once(SeitenElement::SvgSeite { svg: &self.svg }))
            .collect()
    }

    /// Seite als PNG (Vorschau).
    pub fn png(&self, fonts: &Fonts, dpi: f64) -> Result<Vec<u8>> {
        use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
        let px = |mm: f64| mm_to_px(mm, dpi).round().max(1.0) as u32;
        let (w, h) = (px(self.breite_mm), px(self.hoehe_mm));
        let mut bild = Pixmap::new(w, h).ok_or_else(|| Error::Png(format!("Seite {w}x{h} zu gross")))?;
        bild.fill(Color::WHITE);
        let ppm = dpi / MM_PER_INCH;
        for b in &self.bilder {
            match b {
                Bild::Grafik(p) => raster::zeichne_grafik(&mut bild, p, ppm),
                Bild::Zeichen { k, ziel } => {
                    let teil = raster::rendere(k, fonts, dpi * ziel.w / k.geometrie.datei.w, None)?;
                    let t = Transform::from_translate((ziel.x * ppm) as f32, (ziel.y * ppm) as f32);
                    bild.draw_pixmap(0, 0, teil.as_ref(), &PixmapPaint::default(), t, None);
                }
            }
        }
        raster::zeichne_svg(&mut bild, &self.svg, fonts, dpi)?;
        raster::png_bytes(&bild, dpi)
    }
}

/// Bild eines Zeichens; `None` = Grafik fehlt.
type ZeichenBild = Option<Inhalt>;

#[derive(Clone)]
enum Inhalt {
    Grafik(Arc<Grafik>),
    Zeichen(Arc<Komposition>),
    /// Blanko-Schild ohne jeden Inhalt.
    Leer,
}

/// Alle Seiten einer Uebersicht mit den Hinweisen dazu.
pub struct Aufbau {
    /// Uebersichtsblaetter, eines je Koffer.
    pub blaetter: Vec<Seite>,
    /// Boegen mit den seitlichen Beschriftungen.
    pub beschriftungen: Vec<Seite>,
    pub hinweise: Vec<ZeichenHinweis>,
    /// Anzahl belegter Zellen mit Zeichen.
    pub anzahl_zeichen: usize,
}

/// Arbeitsstand beim Aufbau der Seiten.
struct Bauer<'a> {
    u: &'a Uebersicht,
    schriften: Schriften<'a>,
    bilder: HashMap<(String, Darstellung), ZeichenBild>,
    logo: Option<Arc<Grafik>>,
    hinweise: Vec<ZeichenHinweis>,
}

/// Darstellung eines Zeichens in einer Zelle. Blanko-Schilder haben keine Grafik und erscheinen
/// deshalb immer wie exportiert. Liefert nie [`Darstellung::Dateiname`]: Der Name steht im Text der Zelle.
fn darstellung(k: &Koffer, zelle: &Zelle, spec: &ZeichenSpec, layout: Layout) -> Darstellung {
    if matches!(spec.vorlage, VorlageRef::Blanko { .. }) {
        return Darstellung::Exportiert;
    }
    let blatt = match layout {
        Layout::S1 => k.darstellung_s1,
        Layout::S2 => k.darstellung,
    };
    match zelle.darstellung.unwrap_or(blatt) {
        Darstellung::Exportiert => Darstellung::Exportiert,
        Darstellung::Grafik | Darstellung::Dateiname => Darstellung::Grafik,
    }
}

/// Druckeinstellungen fuer das Abbild auf dem Blatt: fertiges Schild ohne Beschnittzugabe.
fn ohne_beschnitt(cfg: &DruckConfig) -> DruckConfig {
    let mut cfg = cfg.clone();
    cfg.s1.groesse.beschnitt_mm = 0.0;
    cfg.s2.beschnitt_mm = 0.0;
    cfg
}

/// Laedt bzw. komponiert ein Zeichen. Nicht lesbare Grafiken gelten als fehlend.
fn zeichen_bild(
    z: &UebersichtZeichen,
    cfg: &DruckConfig,
    d: Darstellung,
    suche: &Vorlagensuche,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> Result<ZeichenBild> {
    let mut spec = z.spec.clone();
    if let VorlageRef::Datei { pfad } = &z.spec.vorlage {
        let Some(gefunden) = suche.finde(pfad, &z.kategorie, &z.name) else { return Ok(None) };
        match cache.hole(&gefunden, fonts) {
            Ok(g) if d == Darstellung::Grafik => return Ok(Some(Inhalt::Grafik(g))),
            Ok(_) => spec.vorlage = VorlageRef::Datei { pfad: gefunden },
            Err(e) => {
                log::warn!("Grafik nicht lesbar: {e}");
                return Ok(None);
            }
        }
    }
    let cfg = ohne_beschnitt(cfg);
    cfg.validiert().map_err(|e| Error::Config(format!("„{}“: {e}", z.name)))?;
    let k = komponiere(&spec, &cfg, fonts, cache, ComposeOptionen::default())?;
    let leer = matches!(spec.vorlage, VorlageRef::Blanko { blanko: crate::katalog::BlankoArt::Leer });
    Ok(Some(if leer { Inhalt::Leer } else { Inhalt::Zeichen(Arc::new(k)) }))
}

impl Aufbau {
    /// Baut alle Seiten auf.
    pub fn neu(u: &Uebersicht, suche: &Vorlagensuche, fonts: &Fonts, cache: &GrafikCache) -> Result<Self> {
        u.validiert()?;
        let zeichen: HashMap<&str, (&UebersichtZeichen, &DruckConfig)> =
            u.zeichen_mit_config().map(|(z, c)| (z.id.as_str(), (z, c))).collect();
        let mut gesehen = HashSet::new();
        let mut aufgaben = Vec::new();
        for k in &u.koffer {
            for zelle in &k.zellen {
                let Some((z, cfg)) = zelle.zeichen.as_deref().and_then(|id| zeichen.get(id)) else {
                    continue;
                };
                let d = darstellung(k, zelle, &z.spec, cfg.layout);
                if gesehen.insert((z.id.as_str(), d)) {
                    aufgaben.push((*z, *cfg, d));
                }
            }
        }
        let bilder = aufgaben
            .into_par_iter()
            .map(|(z, cfg, d)| Ok(((z.id.clone(), d), zeichen_bild(z, cfg, d, suche, fonts, cache)?)))
            .collect::<Result<HashMap<_, _>>>()?;
        let mut b = Bauer {
            u,
            schriften: Schriften { fonts, geladen: HashMap::new() },
            bilder,
            logo: u.logo.as_deref().map(|l| lade_logo(l, fonts)).transpose()?,
            hinweise: Vec::new(),
        };
        let blaetter = (0..u.koffer.len()).map(|i| b.blatt(i, &zeichen)).collect::<Result<Vec<_>>>()?;
        let beschriftungen = b.beschriftungen()?;
        for (gesucht, verwendet) in b.schriften.ersetzt() {
            let text = format!("Schrift '{gesucht}' nicht gefunden, verwende '{verwendet}'");
            b.hinweis(0, "Alle Blätter", HinweisArt::SchriftFallback, text);
        }
        Ok(Self {
            blaetter,
            beschriftungen,
            hinweise: b.hinweise,
            anzahl_zeichen: u.koffer.iter().flat_map(|k| &k.zellen).filter(|z| z.zeichen.is_some()).count(),
        })
    }
}

impl Bauer<'_> {
    /// Merkt einen Hinweis; jeder nur einmal.
    fn hinweis(&mut self, blatt: usize, wo: &str, art: HinweisArt, text: String) {
        let neu = ZeichenHinweis { position: blatt, zeichen: wo.to_string(), hinweis: Hinweis { art, text } };
        let doppelt = |h: &ZeichenHinweis| {
            h.position == neu.position && h.zeichen == neu.zeichen && h.hinweis == neu.hinweis
        };
        if !self.hinweise.iter().any(doppelt) {
            self.hinweise.push(neu);
        }
    }

    /// Passt Text ein und meldet, wenn er kleiner oder gekuerzt werden musste.
    fn text(
        &mut self,
        (text, familie, fett, pt): (&str, &str, bool, f64),
        (breite, hoehe): (f64, f64),
        blatt: usize,
        wo: &str,
    ) -> Result<(TextBlock, Arc<FontFace>)> {
        let face = self.schriften.hole(familie, fett)?;
        let b = einpassen(&face, text, pt, breite, hoehe);
        if b.gekuerzt {
            self.hinweis(blatt, wo, HinweisArt::TextZuLang, format!("Text zu lang für den Platz: {text}"));
        } else if b.verkleinert {
            let neu = b.groesse_mm / pt_to_mm(1.0);
            self.hinweis(
                blatt,
                wo,
                HinweisArt::TextVerkleinert,
                format!("Text verkleinert auf {neu:.1} pt: {text}"),
            );
        }
        Ok((b, face))
    }

    /// Platziert eine Grafik und warnt, wenn ein Rasterbild zu grob ist oder Schriften fehlen.
    fn grafik(&mut self, g: &Arc<Grafik>, platz: &Rect, blatt: usize, wo: &str) -> Bild {
        let ziel = einpassen_rect(g.inhalt.w, g.inhalt.h, platz);
        if let Some(dpi) = g.effektive_dpi(ziel.w).filter(|d| *d < MIN_RASTER_DPI) {
            let text = format!("Rasterbild hat nur ca. {dpi:.0} DPI (empfohlen: mind. {MIN_RASTER_DPI:.0})");
            self.hinweis(blatt, wo, HinweisArt::RasterAufloesungNiedrig, text);
        }
        if !g.fehlende_schriften.is_empty() {
            let text = format!(
                "Vorlage verwendet nicht installierte Schrift(en): {} (wird ersetzt)",
                g.fehlende_schriften.join(", ")
            );
            self.hinweis(blatt, wo, HinweisArt::SchriftInVorlageFehlt, text);
        }
        Bild::Grafik(Platzierung { grafik: g.clone(), ziel })
    }

    fn blatt(
        &mut self,
        index: usize,
        zeichen: &HashMap<&str, (&UebersichtZeichen, &DruckConfig)>,
    ) -> Result<Seite> {
        let k = &self.u.koffer[index];
        let geo = k.geometrie();
        let mut svg = SvgBuilder::new(geo.seite_w, geo.seite_h);
        let mut bilder = Vec::new();
        self.kopf(index, &geo, &mut svg, &mut bilder)?;

        let feld = |z: usize, s: usize, zeilen: usize, spalten: usize| {
            Rect::new(
                geo.raster.x + s as f64 * geo.zelle_w,
                geo.raster.y + z as f64 * geo.zelle_h,
                spalten as f64 * geo.zelle_w,
                zeilen as f64 * geo.zelle_h,
            )
        };
        let mut belegt = HashSet::new();
        let mut fehlend = Vec::new();
        for zelle in &k.zellen {
            for r in zelle.zeile..zelle.zeile + zelle.zeilen {
                belegt.extend((zelle.spalte..zelle.spalte + zelle.spalten).map(|s| (r, s)));
            }
            let r = feld(zelle.zeile, zelle.spalte, zelle.zeilen, zelle.spalten);
            svg.rect_stroke(r.x, r.y, r.w, r.h, LINIE, RASTER_LINIE_MM);
            let z = zelle.zeichen.as_deref().and_then(|id| zeichen.get(id)).copied();
            if self.zelle(index, k, zelle, z, r.inset(ZELLE_INNEN_MM), &mut svg, &mut bilder)? {
                fehlend.push(r);
            }
        }
        for z in 0..k.zeilen {
            for s in (0..k.spalten).filter(|s| !belegt.contains(&(z, *s))) {
                let r = feld(z, s, 1, 1);
                svg.rect_stroke(r.x, r.y, r.w, r.h, LINIE, RASTER_LINIE_MM);
            }
        }
        // Rote Rahmen zuletzt, damit Rasterlinien sie nicht ueberdecken
        for r in fehlend {
            let r = r.inset(FEHLT_LINIE_MM / 2.0);
            svg.rect_stroke(r.x, r.y, r.w, r.h, FEHLT_ROT, FEHLT_LINIE_MM);
        }
        Ok(Seite { breite_mm: geo.seite_w, hoehe_mm: geo.seite_h, bilder, svg: svg.finish() })
    }

    /// Kopfzeile: Ueberschrift links, Nummer und Eigentuemer rechts, ganz rechts das Logo.
    fn kopf(
        &mut self,
        index: usize,
        geo: &BlattGeometrie,
        svg: &mut SvgBuilder,
        bilder: &mut Vec<Bild>,
    ) -> Result<()> {
        let u = self.u;
        let k = &u.koffer[index];
        let masse = k.format.masse();
        let (blatt, wo) = (index + 1, "Kopfzeile");
        let mitte = |h: f64| geo.kopf.y + (geo.kopf.h - h) / 2.0;
        let mut rechts = geo.kopf.right();
        if let Some(g) = self.logo.clone().filter(|_| k.logo_zeigen) {
            let (w, h) = masse.logo_mm;
            let h = h.min(geo.kopf.h);
            let bild = self.grafik(&g, &Rect::new(rechts - w, mitte(h), w, h), blatt, "Logo");
            // Schmale Logos an den rechten Rand ruecken
            if let Bild::Grafik(mut p) = bild {
                p.ziel.x = rechts - p.ziel.w;
                rechts = p.ziel.x - TEILE_ABSTAND_MM;
                bilder.push(Bild::Grafik(p));
            }
        }
        let platz = (geo.kopf.w * NUMMER_ANTEIL, geo.kopf.h / 2.0);
        // Nummer (fett) und Eigentuemer untereinander, was fehlt, belegt keinen Platz
        let nummer = u.nummer(index);
        let angaben = [
            (nummer.as_str(), true, NUMMER_PT, k.nummer_zeigen),
            (u.eigentuemer.trim(), false, EIGENTUEMER_PT, k.eigentuemer_zeigen),
        ];
        let mut block = Vec::new();
        for (text, fett, pt, zeigen) in angaben {
            if zeigen && !text.is_empty() {
                let (b, f) =
                    self.text((text, &u.schrift, fett, pt * masse.schrift_faktor), platz, blatt, wo)?;
                block.push((b, f, fett));
            }
        }
        let block_w = block.iter().map(|(b, f, _)| textbreite(b, f)).fold(0.0, f64::max);
        let mut y = mitte(block.iter().map(|(b, _, _)| b.hoehe()).sum());
        for (b, f, fett) in &block {
            schreibe(svg, b, f, *fett, Rgb::SCHWARZ, rechts, y, Anker::Ende);
            y += b.hoehe();
        }
        if !k.ueberschrift.trim().is_empty() {
            let w = rechts - block_w - TEILE_ABSTAND_MM - geo.kopf.x;
            let (b, f) = self.text(
                (&k.ueberschrift, &u.schrift, true, k.ueberschrift_pt),
                (w, geo.kopf.h),
                blatt,
                wo,
            )?;
            let farbe = Rgb::aus_hex(&k.ueberschrift_farbe).unwrap_or(Rgb::SCHWARZ);
            schreibe(svg, &b, &f, true, farbe, geo.kopf.x, mitte(b.hoehe()), Anker::Start);
        }
        Ok(())
    }

    /// Inhalt einer Zelle; `true` = die Grafik fehlt (roter Rahmen).
    #[allow(clippy::too_many_arguments)]
    fn zelle(
        &mut self,
        index: usize,
        k: &Koffer,
        zelle: &Zelle,
        z: Option<(&UebersichtZeichen, &DruckConfig)>,
        innen: Rect,
        svg: &mut SvgBuilder,
        bilder: &mut Vec<Bild>,
    ) -> Result<bool> {
        let blatt = index + 1;
        let ort = format!("Spalte {}, Zeile {}", zelle.spalte + 1, zelle.zeile + 1);
        let wo = z.map_or_else(|| ort.clone(), |(z, _)| format!("{} ({ort})", z.name));
        let mitte_x = innen.x + innen.w / 2.0;
        let mut platz = innen;
        if !zelle.text.trim().is_empty() {
            let hoehe = if z.is_some() { innen.h * TEXT_ANTEIL_MAX } else { innen.h };
            let schrift = zelle.schrift.as_deref().unwrap_or(&self.u.schrift).to_string();
            let (b, f) = self.text(
                (zelle.text.trim_end(), &schrift, zelle.fett, zelle.schrift_pt),
                (innen.w, hoehe),
                blatt,
                &wo,
            )?;
            let farbe = Rgb::aus_hex(&zelle.farbe).unwrap_or(Rgb::SCHWARZ);
            let y =
                if z.is_some() { innen.bottom() - b.hoehe() } else { innen.y + (innen.h - b.hoehe()) / 2.0 };
            schreibe(svg, &b, &f, zelle.fett, farbe, mitte_x, y, Anker::Mitte);
            platz.h = (y - ZELLE_INNEN_MM - innen.y).max(0.0);
        }
        let Some((z, cfg)) = z else { return Ok(false) };
        let d = darstellung(k, zelle, &z.spec, cfg.layout);
        match self.bilder.get(&(z.id.clone(), d)).cloned().flatten() {
            Some(Inhalt::Grafik(g)) => bilder.push(self.grafik(&g, &platz, blatt, &wo)),
            Some(Inhalt::Zeichen(komp)) => {
                let ziel = einpassen_rect(komp.geometrie.datei.w, komp.geometrie.datei.h, &platz);
                // Die Hinweise zum Schild selbst standen schon beim Export des Projekts
                bilder.push(Bild::Zeichen { k: komp, ziel });
            }
            Some(Inhalt::Leer) => {}
            None => {
                self.hinweis(blatt, &wo, HinweisArt::GrafikFehlt, GRAFIK_FEHLT.into());
                let face = self.schriften.hole(&self.u.schrift, true)?;
                let normal = self.schriften.hole(&self.u.schrift, false)?;
                let text = einpassen(&face, GRAFIK_FEHLT, FEHLT_PT, platz.w, platz.h / 2.0);
                let name = einpassen(&normal, &z.name, FEHLT_PT, platz.w, platz.h / 2.0);
                let y = platz.y + (platz.h - text.hoehe() - name.hoehe()) / 2.0;
                schreibe(svg, &text, &face, true, FEHLT_ROT, mitte_x, y, Anker::Mitte);
                schreibe(svg, &name, &normal, false, Rgb::SCHWARZ, mitte_x, y + text.hoehe(), Anker::Mitte);
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Boegen mit den seitlichen Beschriftungen aller Koffer.
    fn beschriftungen(&mut self) -> Result<Vec<Seite>> {
        let l = self.u.beschriftung;
        let bogen = l.bogen().ok_or_else(|| Error::Config("Beschriftung passt nicht auf DIN A4".into()))?;
        let liste: Vec<usize> =
            (0..self.u.koffer.len()).flat_map(|i| std::iter::repeat_n(i, l.anzahl)).collect();
        let mut seiten = Vec::new();
        for teil in liste.chunks(bogen.spalten * bogen.zeilen) {
            let mut svg = SvgBuilder::new(bogen.seite_w, bogen.seite_h);
            let mut bilder = Vec::new();
            for (platz, koffer) in teil.iter().enumerate() {
                let r = Rect::new(
                    BOGEN_RAND_MM + (platz % bogen.spalten) as f64 * (l.breite_mm + l.abstand_mm),
                    BOGEN_RAND_MM + (platz / bogen.spalten) as f64 * (l.hoehe_mm + l.abstand_mm),
                    l.breite_mm,
                    l.hoehe_mm,
                );
                svg.rect_gestrichelt(r.x, r.y, r.w, r.h, LINIE, SCHNITT_LINIE_MM, SCHNITT_STRICH_MM);
                self.beschriftung(*koffer, r, &mut svg, &mut bilder)?;
            }
            seiten.push(Seite {
                breite_mm: bogen.seite_w,
                hoehe_mm: bogen.seite_h,
                bilder,
                svg: svg.finish(),
            });
        }
        Ok(seiten)
    }

    /// Eine Beschriftung: Logo, Ueberschrift mit Eigentuemer und Nummer nach [`LabelLayout`].
    fn beschriftung(
        &mut self,
        index: usize,
        r: Rect,
        svg: &mut SvgBuilder,
        bilder: &mut Vec<Bild>,
    ) -> Result<()> {
        let u = self.u;
        let l = u.beschriftung;
        let k = &u.koffer[index];
        let (blatt, wo) = (index + 1, "Beschriftung");
        let hoehe = r.h - 2.0 * LABEL_INNEN_MM;
        let mitte = |h: f64| r.y + (r.h - h) / 2.0;
        let mut links = r.x + TEILE_ABSTAND_MM;
        let mut rechts = r.right() - TEILE_ABSTAND_MM;
        if let Some(g) = self.logo.clone().filter(|_| l.logo_zeigen) {
            let h = (r.h * LABEL_LOGO_HOEHE.0).min(LABEL_LOGO_HOEHE.1);
            let bild =
                self.grafik(&g, &Rect::new(links, mitte(h), r.w * LABEL_LOGO_BREITE, h), blatt, "Logo");
            if let Bild::Grafik(mut p) = bild {
                if l.layout == LabelLayout::LogoRechts {
                    p.ziel.x = rechts - p.ziel.w;
                    rechts = p.ziel.x - TEILE_ABSTAND_MM;
                } else {
                    p.ziel.x = links;
                    links = p.ziel.right() + TEILE_ABSTAND_MM;
                }
                bilder.push(Bild::Grafik(p));
            }
        }
        if l.nummer_zeigen {
            let (b, f) = self.text(
                (&u.nummer(index), &u.schrift, true, (l.schrift_pt * LABEL_NUMMER).max(SCHRIFT_PT.0)),
                (r.w * LABEL_NUMMER_ANTEIL, hoehe),
                blatt,
                wo,
            )?;
            schreibe(svg, &b, &f, true, Rgb::SCHWARZ, rechts, mitte(b.hoehe()), Anker::Ende);
            rechts -= textbreite(&b, &f) + TEILE_ABSTAND_MM;
        }
        let w = rechts - links;

        let eigentuemer = Some(u.eigentuemer.trim()).filter(|e| !e.is_empty() && l.eigentuemer_zeigen);
        let eig = match eigentuemer {
            Some(e) => Some(self.text(
                (e, &u.schrift, false, (l.schrift_pt * LABEL_EIGENTUEMER).max(SCHRIFT_PT.0)),
                (w, hoehe * LABEL_EIGENTUEMER_ANTEIL),
                blatt,
                wo,
            )?),
            None => None,
        };
        let eig_h = eig.as_ref().map_or(0.0, |(b, _)| b.hoehe());
        let titel = match k.ueberschrift.trim() {
            "" => None,
            t => Some(self.text((t, &u.schrift, true, l.schrift_pt), (w, hoehe - eig_h), blatt, wo)?),
        };
        let (x, anker) = if l.layout == LabelLayout::Zentriert {
            // Mitte der Beschriftung; breiter Text rueckt so weit, dass er Logo und Nummer nicht beruehrt
            let halb =
                [&titel, &eig].into_iter().flatten().map(|(b, f)| textbreite(b, f)).fold(0.0, f64::max) / 2.0;
            ((r.x + r.w / 2.0).min(rechts - halb).max(links + halb), Anker::Mitte)
        } else {
            (links, Anker::Start)
        };
        let mut y = mitte(titel.as_ref().map_or(0.0, |(b, _)| b.hoehe()) + eig_h);
        if let Some((b, f)) = &titel {
            let farbe = Rgb::aus_hex(&k.ueberschrift_farbe).unwrap_or(Rgb::SCHWARZ);
            schreibe(svg, b, f, true, farbe, x, y, anker);
            y += b.hoehe();
        }
        if let Some((b, f)) = &eig {
            schreibe(svg, b, f, false, Rgb::SCHWARZ, x, y, anker);
        }
        Ok(())
    }
}

/// Seiten als Vektor-PDF.
pub fn pdf(seiten: &[Seite], titel: &str, text_als_pfade: bool, fonts: &Fonts) -> Result<Vec<u8>> {
    let mut doc = PdfDokument::new(
        fonts,
        PdfOptionen { titel: titel.into(), ersteller: format!("{PROGRAMM} {VERSION}"), text_als_pfade },
    );
    // Alle Quellen einmal parallel umwandeln, danach Seiten anhaengen
    let elemente: Vec<Vec<SeitenElement>> = seiten.iter().map(|s| s.elemente()).collect();
    doc.vorbereiten(elemente.iter().flatten())?;
    for (s, e) in seiten.iter().zip(&elemente) {
        doc.seite(s.breite_mm, s.hoehe_mm, None, e)?;
    }
    Ok(doc.finish())
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

/// Auftrag fuer einen Export: neues Verzeichnis mit PDFs und Uebersichtsdatei.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UebersichtAuftrag {
    pub uebersicht: Uebersicht,
    /// Uebersichtsblaetter ausgeben.
    pub blaetter: bool,
    /// Seitliche Beschriftungen ausgeben.
    pub beschriftungen: bool,
    #[serde(default)]
    pub text_als_pfade: bool,
    pub vorlagen_ordner: PathBuf,
    pub ziel_ordner: PathBuf,
}

/// Uebersichtsdatei: der ganze Stand samt den Originaldaten der Projekte.
#[derive(Serialize)]
struct UebersichtSession<'a> {
    format: &'static str,
    version: u32,
    uebersicht: &'a Uebersicht,
}

/// Fuehrt den Export aus. Jeder Export bekommt sein eigenes Verzeichnis, aeltere bleiben.
pub fn exportiere(
    auftrag: &UebersichtAuftrag,
    suche: &Vorlagensuche,
    fonts: &Fonts,
    cache: &GrafikCache,
    fortschritt: &dyn Fortschritt,
) -> Result<ExportBericht> {
    let start = Instant::now();
    let u = &auftrag.uebersicht;
    log::info!(
        "Uebersicht-Export gestartet: {} Koffer, Ziel {}",
        u.koffer.len(),
        auftrag.ziel_ordner.display()
    );
    if !auftrag.blaetter && !auftrag.beschriftungen {
        return Err(Error::Config("Es ist keine Ausgabe gewählt".into()));
    }
    let schritt = |n: usize, text: &str| {
        fortschritt.melde(n, EXPORT_SCHRITTE, text);
        if fortschritt.abgebrochen() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    };
    let aufbau = Aufbau::neu(u, suche, fonts, cache)?;
    schritt(1, "Seiten vorbereitet")?;

    let jetzt = chrono::Local::now();
    let zeitstempel = jetzt.format("%Y-%m-%d_%H-%M").to_string();
    let mut ausgaben: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut anzahl_seiten = 0;
    for (nr, an, seiten, datei, titel) in [
        (2, auftrag.blaetter, &aufbau.blaetter, "Uebersichtsblaetter", "Übersichtsblätter"),
        (3, auftrag.beschriftungen, &aufbau.beschriftungen, "Beschriftungen", "Seitliche Beschriftungen"),
    ] {
        if an {
            let bytes = pdf(seiten, titel, auftrag.text_als_pfade, fonts)?;
            ausgaben.push((PathBuf::from(format!("{zeitstempel}_{datei}.pdf")), bytes));
            anzahl_seiten += seiten.len();
        }
        schritt(nr, titel)?;
    }

    // Erst jetzt schreiben: Ein abgebrochener Export hinterlaesst keinen halben Ordner
    let ordner = eindeutiger_ordner(
        &auftrag.ziel_ordner,
        &format!("{zeitstempel}_Uebersicht_{}_{}", u.koffer.len(), dateiteil(&u.bezeichnung)),
    );
    std::fs::create_dir_all(&ordner).map_err(|e| Error::io(&ordner, e))?;
    let mut dateien = Vec::new();
    for (name, bytes) in ausgaben {
        let pfad = ordner.join(name);
        std::fs::write(&pfad, bytes).map_err(|e| Error::io(&pfad, e))?;
        dateien.push(pfad);
    }
    let bericht_datei = if aufbau.hinweise.is_empty() {
        None
    } else {
        let zeitpunkt = jetzt.format("%d.%m.%Y %H:%M").to_string();
        Some(schreibe_bericht(&ordner, &aufbau.hinweise, &zeitpunkt, "Nummer des Blatts, 0 = alle Blätter")?)
    };
    let session = UebersichtSession { format: SESSION_FORMAT, version: SESSION_VERSION, uebersicht: u };
    let session_datei = ordner.join(format!("{zeitstempel}_Uebersicht{SESSION_ENDUNG}"));
    let json = serde_json::to_string_pretty(&session).map_err(|e| Error::Config(e.to_string()))?;
    std::fs::write(&session_datei, json).map_err(|e| Error::io(&session_datei, e))?;
    fortschritt.melde(EXPORT_SCHRITTE, EXPORT_SCHRITTE, "Dateien geschrieben");
    let dauer_ms = start.elapsed().as_millis();
    log::info!("Uebersicht-Export fertig: {anzahl_seiten} Seiten, {dauer_ms} ms -> {}", ordner.display());
    Ok(ExportBericht {
        ordner,
        dateien,
        anzahl_zeichen: aufbau.anzahl_zeichen,
        anzahl_seiten,
        hinweise: aufbau.hinweise,
        bericht_datei,
        session_datei: Some(session_datei),
        dauer_ms,
    })
}

/// Text fuer einen Ordnernamen: nur Buchstaben und Ziffern.
fn dateiteil(text: &str) -> String {
    let t: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    if t.is_empty() {
        "Koffer".into()
    } else {
        t
    }
}
