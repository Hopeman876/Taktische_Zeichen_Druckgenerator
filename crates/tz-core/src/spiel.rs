//! Spiele: Taktisches Zeichen Memory, Quiz und Bingo.
//!
//! Memory und Quiz bestehen aus **Kartenpaaren**, je Zeichen zwei Kompositionen gleicher Groesse
//! (Memory: quadratisch, `DruckConfig::spiel`; Quiz: Zellen eines Rasters auf A4 quer). Die
//! Kompositionen entstehen mit derselben Pipeline wie die Einzelzeichen; Layout, Schrift und
//! Auto-Verkleinerung gelten also unveraendert:
//!
//! | Spiel  | erste Karte                        | zweite Karte                          |
//! |--------|------------------------------------|---------------------------------------|
//! | Memory | "Nur Grafik" (ganze Karte)         | Dateiname ohne Grafik, mittig         |
//! | Quiz   | Grafik oben (Platz fuer den Text frei) | Grafik oben + Dateiname unten     |
//!
//! Die Seiten werden von einem **Seitenplan** beschrieben ([`plane_seiten`]): Zu jedem Block von
//! `pro_seite` Zeichen gehoeren zwei Seiten (Memory: Grafik- und Textkarten, Quiz: Quizseite und
//! Loesung), abwechselnd angeordnet. Auf beiden Seiten eines Blocks liegt dasselbe Zeichen am
//! selben Rasterplatz. PDF und Vorschau nutzen dieselbe Platzierung.
//!
//! Die **Quizseite** ist ein beschriftetes Raster wie bei "Schiffe versenken": Spalten A, B, C ...
//! oben, Zeilen 1, 2, 3 ... links. Die Zeilennummern laufen ueber Folgeseiten weiter, damit jede
//! Koordinate eindeutig bleibt ([`quiz_raster`], [`quiz_beschriftung_svg`]).
//!
//! **Bingo** hat drei Seitenarten: Spielerkarten (ausgeloste Felder mit Grafiken, Auslosung in
//! [`crate::bingo`]), Ziehkarten mit den Namen (wie die Textkarten des Memory) und eine
//! Kontrollliste fuer die Spielleitung (wie die Loesungsseite des Quiz). Bei 5x5 liegt eine
//! Spielerkarte auf A4 hoch, bei 3x3 und 4x4 liegen zwei nebeneinander auf A4 quer ([`bingo_seite`]).

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bingo::{lose_karten, BingoFeld, BingoKarte};
use crate::compose::{ComposeOptionen, Hinweis, HinweisArt, Komposition, ZeichenSpec};
use crate::config::{DruckConfig, Groesse, Layout};
use crate::error::{Error, Result};
use crate::export::bogen::{BogenLayout, A4_KURZ_MM, A4_LANG_MM};
use crate::export::pdf::{PdfDokument, PdfOptionen, SeitenElement};
use crate::export::raster::{self, SeitenKarte, SeitenRahmen};
use crate::fonts::Fonts;
use crate::geometry::Rect;
use crate::job::{
    druckhinweis_svg, eindeutiger_ordner, schreibe_bericht, ExportBericht, Fortschritt, GrafikCache,
    ZeichenHinweis, POSITION_PROJEKT, PROGRAMM, VERSION,
};
use crate::katalog::{BlankoArt, VorlageRef};
use crate::modus::{GrafikPosition, Modus};
use crate::svg::{Anker, Rgb, SvgBuilder};

/// Sicherheitsabstand zwischen Kartenrand und Inhalt in mm.
const KARTE_SICHERHEIT_MM: f64 = 3.0;
/// Schnittkanten der Memory-Karten (wie beim Schnittbogen: blau, 0,5 pt).
const RAHMEN_RGB: [f32; 3] = [0.0, 0.0, 1.0];
const RAHMEN_DICKE_PT: f32 = 0.5;
/// Schritte der Fortschrittsmeldung beim Export: Karten, PDF, Dateien.
const EXPORT_SCHRITTE: usize = 3;

/// Seitenrand der Quizseite in mm (die Beschriftung kommt innerhalb des Rands hinzu).
const QUIZ_RAND_MM: f64 = 10.0;
/// Breite der Zeilenbeschriftung bzw. Hoehe der Spaltenbeschriftung in mm.
const QUIZ_BESCHRIFTUNG_MM: f64 = 12.0;
/// Zellhoehe im Verhaeltnis zur Zellbreite: mindestens (sonst kommen Zeilen auf die Folgeseite,
/// damit der Name unter dem Zeichen Platz hat) und hoechstens (sonst wirken die Zellen gestreckt).
const QUIZ_ZELLE_MIN_FAKTOR: f64 = 1.25;
const QUIZ_ZELLE_MAX_FAKTOR: f64 = 1.4;
/// Sicherheitsabstand zwischen Zellrand und Inhalt in mm.
const QUIZ_SICHERHEIT_MM: f64 = 1.5;
/// Schriftgroessen der Beschriftung in mm und Lage der Grundlinie (Anteil der Schriftgroesse
/// unterhalb der Mitte), damit Buchstaben und Ziffern optisch mittig sitzen.
const QUIZ_BUCHSTABE_MM: f64 = 7.5;
const QUIZ_ZIFFER_MM: f64 = 9.0;
const QUIZ_GRUNDLINIE_FAKTOR: f64 = 0.36;
/// Linienstaerke der Zellen in mm.
const QUIZ_ZELLLINIE_MM: f64 = 0.25;
/// Farben der Beschriftung (wie in der Vorlage): Ecke, Spaltenkopf, Zellrand, Zeilen im Wechsel.
const QUIZ_ECKE: Rgb = Rgb(128, 128, 128);
const QUIZ_KOPF: Rgb = Rgb(91, 155, 213);
const QUIZ_ZELLRAND: Rgb = Rgb(157, 195, 230);
const QUIZ_ZEILEN: [(Rgb, Rgb); 4] = [
    (Rgb(192, 0, 0), Rgb::WEISS),
    (Rgb(84, 130, 53), Rgb::WEISS),
    (Rgb(68, 114, 196), Rgb::WEISS),
    (Rgb(255, 192, 0), Rgb::SCHWARZ),
];
/// Kennung und Version der Spiel-Sitzungsdatei im Ausgabeordner.
const SESSION_FORMAT: &str = "tzdg-spiel";
const SESSION_VERSION: u32 = 1;
/// Endung der Sitzungsdatei.
const SESSION_ENDUNG: &str = ".tzdg-spiel.json";
/// Beim Memory mindestens so viele volle Seitenbloecke als Standard (je Block Grafik + Text).
const MEMORY_STANDARD_BLOECKE: usize = 2;

/// Bingo-Spielerkarten: Seitenrand, Kopf (Titel) und Fuss (Kartennummer) einer Karte sowie der
/// Abstand zweier Karten auf einer Seite (Schnittlinie in der Mitte), alles in mm.
const BINGO_RAND_MM: f64 = 10.0;
const BINGO_KOPF_MM: f64 = 16.0;
const BINGO_FUSS_MM: f64 = 8.0;
const BINGO_ABSTAND_MM: f64 = 20.0;
/// Ab dieser Feldgroesse eine Spielerkarte je Seite (A4 hoch), darunter zwei (A4 quer).
const BINGO_EINZELN_AB: usize = 5;
/// Sicherheitsabstand zwischen Feldrand und Grafik in mm.
const BINGO_SICHERHEIT_MM: f64 = 2.5;
/// Titel, Schriftgroessen (mm) und Linien der Spielerkarte.
const BINGO_TITEL: &str = "BINGO";
const BINGO_TITEL_MM: f64 = 10.0;
/// Luecke zwischen Titelbalken und Feld in mm.
const BINGO_TITEL_LUECKE_MM: f64 = 2.0;
const BINGO_FUSS_SCHRIFT_MM: f64 = 3.5;
const BINGO_JOKER: &str = "JOKER";
/// Schriftgroesse des Jokers im Verhaeltnis zur Feldgroesse (5 fette Buchstaben passen sicher).
const BINGO_JOKER_FAKTOR: f64 = 0.2;
const BINGO_LINIE_MM: f64 = 0.5;
const BINGO_SCHNITT_MM: f64 = 0.2;
const BINGO_LINIE: Rgb = Rgb(0, 70, 127);
const BINGO_JOKER_FLAECHE: Rgb = QUIZ_ZELLRAND;
const BINGO_GRAU: Rgb = QUIZ_ECKE;
/// Kontrollliste: Titel ueber dem Raster (Schriftgroesse in mm).
const KONTROLLE_TITEL_MM: f64 = 5.0;
/// Kennzeichnung von Hinweisen, die das ganze Spiel betreffen (kein einzelnes Zeichen).
const SPIEL_HINWEIS_NAME: &str = "Bingo-Karten";

/// Die beiden Spiele.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spielart {
    Memory,
    Quiz,
    Bingo,
}

/// Beschreibung eines Spiels fuer die Oberflaeche.
#[derive(Debug, Clone, Serialize)]
pub struct SpielInfo {
    pub id: Spielart,
    pub label: &'static str,
    pub beschreibung: &'static str,
}

impl Spielart {
    pub const ALLE: [Spielart; 3] = [Spielart::Memory, Spielart::Quiz, Spielart::Bingo];

    pub fn label(self) -> &'static str {
        match self {
            Spielart::Memory => "Taktisches Zeichen Memory",
            Spielart::Quiz => "Taktisches Zeichen Schiffe versenken",
            Spielart::Bingo => "Taktisches Zeichen Bingo",
        }
    }

    /// Kurzname fuer Ordner- und Dateinamen.
    pub fn kurzname(self) -> &'static str {
        match self {
            Spielart::Memory => "Memory",
            Spielart::Quiz => "Schiffe_versenken",
            Spielart::Bingo => "Bingo",
        }
    }

    pub fn beschreibung(self) -> &'static str {
        match self {
            Spielart::Memory => {
                "Je Zeichen zwei Karten zum Ausschneiden: eine mit der Grafik, eine mit dem Namen. \
                 Grafik- und Textseiten wechseln sich ab."
            }
            Spielart::Quiz => {
                "A4 quer im Raster mit Spalten (A, B, …) und Zeilen (1, 2, …): Spielblatt mit den Grafiken und \
                 eine gleich angeordnete Lösungsseite mit den Namen. Die Seiten werden nicht zerschnitten."
            }
            Spielart::Bingo => {
                "Spielerkarten mit ausgelosten Grafiken, Ziehkarten mit den Namen zum Ausschneiden und eine \
                 Kontrollliste für die Spielleitung. Gleicher Startwert ergibt dieselben Karten."
            }
        }
    }

    pub fn info(self) -> SpielInfo {
        SpielInfo { id: self, label: self.label(), beschreibung: self.beschreibung() }
    }
}

/// Art einer Seite im Spielbogen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SeitenArt {
    /// Memory: Karten mit Grafik.
    Grafik,
    /// Memory: Karten mit Namen.
    Text,
    /// Quiz: nur Grafiken.
    Quiz,
    /// Quiz: Grafiken mit Namen.
    Loesung,
    /// Bingo: Spielerkarten mit Grafiken.
    Spielerkarten,
    /// Bingo: Karten mit Namen zum Ziehen.
    Ziehkarten,
    /// Bingo: alle Zeichen mit Namen fuer die Spielleitung.
    Kontrollliste,
}

impl SeitenArt {
    pub fn label(self) -> &'static str {
        match self {
            SeitenArt::Grafik => "Grafikkarten",
            SeitenArt::Text => "Textkarten",
            SeitenArt::Quiz => "Spielblatt",
            SeitenArt::Loesung => "Lösungsseite",
            SeitenArt::Spielerkarten => "Spielerkarten",
            SeitenArt::Ziehkarten => "Ziehkarten",
            SeitenArt::Kontrollliste => "Kontrollliste",
        }
    }
}

/// Eine Seite des Spiels: welche Zeichen (Bereich `von..bis` der Auswahl) auf ihr liegen; bei
/// Bingo-Spielerkarten der Bereich der Karten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeitenPlan {
    pub art: SeitenArt,
    pub von: usize,
    pub bis: usize,
    /// Nummer des Blocks (ab 1) und Anzahl der Bloecke.
    pub block: usize,
    pub bloecke: usize,
}

impl SeitenPlan {
    /// Text fuer Blaettern und Vorschau, z.B. "Quizseite 2 von 3".
    pub fn beschriftung(&self) -> String {
        format!("{} {} von {}", self.art.label(), self.block, self.bloecke)
    }

    pub fn anzahl(&self) -> usize {
        self.bis - self.von
    }
}

/// Teilt `anzahl` Zeichen auf Seiten auf: je Block erst die erste, dann die zweite Seitenart.
/// Bingo hat keine Seitenpaare: Hier sind es nur die Spielerkarten (`anzahl` = Karten), die
/// uebrigen Seiten ergaenzt [`plane_bingo`].
pub fn plane_seiten(art: Spielart, anzahl: usize, pro_seite: usize) -> Vec<SeitenPlan> {
    let (erste, zweite) = match art {
        Spielart::Memory => (SeitenArt::Grafik, SeitenArt::Text),
        Spielart::Quiz => (SeitenArt::Quiz, SeitenArt::Loesung),
        Spielart::Bingo => return seiten_bloecke(SeitenArt::Spielerkarten, anzahl, pro_seite),
    };
    let pro_seite = pro_seite.max(1);
    let bloecke = anzahl.div_ceil(pro_seite);
    (0..bloecke)
        .flat_map(|b| {
            let von = b * pro_seite;
            let bis = (von + pro_seite).min(anzahl);
            [erste, zweite].map(|art| SeitenPlan { art, von, bis, block: b + 1, bloecke })
        })
        .collect()
}

/// Fortlaufende Seiten einer Seitenart: `anzahl` Eintraege, `pro_seite` je Seite.
fn seiten_bloecke(art: SeitenArt, anzahl: usize, pro_seite: usize) -> Vec<SeitenPlan> {
    let pro_seite = pro_seite.max(1);
    let bloecke = anzahl.div_ceil(pro_seite);
    (0..bloecke)
        .map(|b| {
            let von = b * pro_seite;
            SeitenPlan { art, von, bis: (von + pro_seite).min(anzahl), block: b + 1, bloecke }
        })
        .collect()
}

/// Seiten des Bingo: Spielerkarten, Ziehkarten, Kontrollliste (in dieser Reihenfolge).
pub fn plane_bingo(
    karten: usize,
    karten_je_seite: usize,
    zeichen: usize,
    zieh_pro_seite: usize,
    kontrolle_pro_seite: usize,
) -> Vec<SeitenPlan> {
    let mut plan = seiten_bloecke(SeitenArt::Spielerkarten, karten, karten_je_seite);
    plan.extend(seiten_bloecke(SeitenArt::Ziehkarten, zeichen, zieh_pro_seite));
    plan.extend(seiten_bloecke(SeitenArt::Kontrollliste, zeichen, kontrolle_pro_seite));
    plan
}

/// Ein gewaehltes Zeichen mit optional korrigiertem Namen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpielZeichen {
    pub vorlage: VorlageRef,
    /// Name auf der Karte; `None` oder leer = Dateiname der Vorlage.
    #[serde(default)]
    pub name: Option<String>,
}

impl SpielZeichen {
    /// Name auf der Karte: Korrektur des Benutzers oder Dateiname (Unterstriche als Leerzeichen).
    pub fn anzeigename(&self) -> String {
        match self.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            Some(n) => n.to_string(),
            None => self.vorlage.name().replace('_', " "),
        }
    }
}

/// Auftrag fuer den Spiel-Export (auch als JSON fuer die CLI).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpielAuftrag {
    pub art: Spielart,
    pub zeichen: Vec<SpielZeichen>,
    #[serde(default)]
    pub config: DruckConfig,
    /// Basisordner; darin wird ein Unterordner mit Zeitstempel angelegt.
    pub ziel_ordner: PathBuf,
}

/// Sitzungsdatei eines Spiel-Exports: der Auftrag samt Kennung. Sie laesst sich unveraendert als
/// Auftrag fuer `tzdg spiel` verwenden (unbekannte Felder werden dort ignoriert).
#[derive(Serialize)]
struct SpielSession<'a> {
    format: &'static str,
    version: u32,
    #[serde(flatten)]
    auftrag: &'a SpielAuftrag,
}

/// Konfiguration fuer die Karten: quadratisch, ohne Beschnitt, Seitenrand der Spiele.
pub fn spiel_config(cfg: &DruckConfig) -> DruckConfig {
    let mut c = cfg.clone();
    c.layout = Layout::S2;
    c.s2 = Groesse {
        hoehe_mm: cfg.spiel.karte_mm,
        breite_mm: cfg.spiel.karte_mm,
        beschnitt_mm: 0.0,
        sicherheitsabstand_mm: KARTE_SICHERHEIT_MM,
    };
    c.export.bogen_rand_horizontal_mm = cfg.spiel.rand_mm;
    c.export.bogen_rand_vertikal_mm = cfg.spiel.rand_mm;
    c.grafik_max_mm = None;
    c
}

/// Raster der Quizseite (A4 quer) fuer `anzahl` Zeichen. Die Zellbreite ergibt sich aus den
/// Spalten; passen die Zeilen nicht mit mindestens [`QUIZ_ZELLE_MIN_FAKTOR`] auf eine Seite,
/// kommen die restlichen Zeilen auf Folgeseiten. `zeilen` ist die Anzahl je Seite.
pub fn quiz_raster(cfg: &DruckConfig, anzahl: usize) -> Result<BogenLayout> {
    cfg.validiert()?;
    let spalten = cfg.spiel.quiz_spalten.max(1) as usize;
    let nutz_w = A4_LANG_MM - 2.0 * QUIZ_RAND_MM - QUIZ_BESCHRIFTUNG_MM;
    let nutz_h = A4_KURZ_MM - 2.0 * QUIZ_RAND_MM - QUIZ_BESCHRIFTUNG_MM;
    let zelle_w = nutz_w / spalten as f64;
    let zeilen_max = ((nutz_h / (zelle_w * QUIZ_ZELLE_MIN_FAKTOR) + 1e-9).floor() as usize).max(1);
    let zeilen = anzahl.div_ceil(spalten).clamp(1, zeilen_max);
    let zelle_h = (nutz_h / zeilen as f64).min(zelle_w * QUIZ_ZELLE_MAX_FAKTOR);
    let offset = QUIZ_RAND_MM + QUIZ_BESCHRIFTUNG_MM;
    Ok(BogenLayout {
        seite_w_mm: A4_LANG_MM,
        seite_h_mm: A4_KURZ_MM,
        querformat: true,
        spalten,
        zeilen,
        offset_x_mm: offset,
        offset_y_mm: offset,
        zeichen_w_mm: zelle_w,
        zeichen_h_mm: zelle_h,
    })
}

/// Konfiguration fuer die Quizzellen: Zellgroesse des Rasters, ohne Beschnitt.
fn quiz_config(cfg: &DruckConfig, layout: &BogenLayout) -> DruckConfig {
    let mut c = cfg.clone();
    c.layout = Layout::S2;
    c.s2 = Groesse {
        hoehe_mm: layout.zeichen_h_mm,
        breite_mm: layout.zeichen_w_mm,
        beschnitt_mm: 0.0,
        sicherheitsabstand_mm: QUIZ_SICHERHEIT_MM,
    };
    c.grafik_max_mm = None;
    c
}

/// Raster eines Spiels auf A4. Beim Quiz haengt die Zeilenzahl von `anzahl` ab, beim Memory nicht.
/// Beim Bingo ist es das Feld der (ersten) Spielerkarte einer Seite.
pub fn spiel_raster(cfg: &DruckConfig, art: Spielart, anzahl: usize) -> Result<BogenLayout> {
    match art {
        Spielart::Memory => BogenLayout::berechne(&spiel_config(cfg)),
        Spielart::Quiz => quiz_raster(cfg, anzahl),
        Spielart::Bingo => {
            cfg.validiert()?;
            Ok(bingo_seite(BingoFeld::aus(&cfg.spiel)).layout())
        }
    }
}

/// Aufteilung einer Seite mit Bingo-Spielerkarten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BingoSeite {
    pub seite_w_mm: f64,
    pub seite_h_mm: f64,
    /// Felder je Zeile und Spalte.
    pub groesse: usize,
    pub karten_je_seite: usize,
    /// Kantenlaenge eines Felds in mm.
    pub feld_mm: f64,
    /// Linke obere Ecke des Felds der ersten Karte.
    pub x0_mm: f64,
    pub y0_mm: f64,
    /// Waagerechter Abstand von einer Karte zur naechsten.
    pub schritt_mm: f64,
}

impl BingoSeite {
    /// Breite (= Hoehe) des ganzen Felds einer Karte.
    pub fn feld_gesamt_mm(&self) -> f64 {
        self.groesse as f64 * self.feld_mm
    }

    /// Felder der ersten Karte als Raster (fuer Oberflaeche und Platzierung).
    pub fn layout(&self) -> BogenLayout {
        BogenLayout {
            seite_w_mm: self.seite_w_mm,
            seite_h_mm: self.seite_h_mm,
            querformat: self.seite_w_mm > self.seite_h_mm,
            spalten: self.groesse,
            zeilen: self.groesse,
            offset_x_mm: self.x0_mm,
            offset_y_mm: self.y0_mm,
            zeichen_w_mm: self.feld_mm,
            zeichen_h_mm: self.feld_mm,
        }
    }

    /// Linke obere Ecke von Feld `feld` der Karte am Platz `platz` der Seite.
    pub fn position(&self, platz: usize, feld: usize) -> (f64, f64) {
        let (x, y) = self.layout().position(feld);
        (x + platz as f64 * self.schritt_mm, y)
    }
}

/// Seitenaufteilung der Spielerkarten: 5x5 einzeln auf A4 hoch, kleinere Felder zu zweit auf A4
/// quer. Die Felder sind quadratisch und so gross wie moeglich.
pub fn bingo_seite(feld: BingoFeld) -> BingoSeite {
    let groesse = feld.groesse.max(1);
    let einzeln = groesse >= BINGO_EINZELN_AB;
    let (w, h, karten) = if einzeln { (A4_KURZ_MM, A4_LANG_MM, 1) } else { (A4_LANG_MM, A4_KURZ_MM, 2) };
    let platz_w = (w - 2.0 * BINGO_RAND_MM - (karten - 1) as f64 * BINGO_ABSTAND_MM) / karten as f64;
    let platz_h = h - 2.0 * BINGO_RAND_MM - BINGO_KOPF_MM - BINGO_FUSS_MM;
    let feld_mm = platz_w.min(platz_h) / groesse as f64;
    let gesamt = groesse as f64 * feld_mm;
    BingoSeite {
        seite_w_mm: w,
        seite_h_mm: h,
        groesse,
        karten_je_seite: karten,
        feld_mm,
        x0_mm: BINGO_RAND_MM + (platz_w - gesamt) / 2.0,
        y0_mm: (h - (BINGO_KOPF_MM + gesamt + BINGO_FUSS_MM)) / 2.0 + BINGO_KOPF_MM,
        schritt_mm: platz_w + BINGO_ABSTAND_MM,
    }
}

/// Konfiguration fuer die Felder der Spielerkarten: quadratisch, ohne Beschnitt.
fn bingo_feld_config(cfg: &DruckConfig, feld_mm: f64) -> DruckConfig {
    let mut c = cfg.clone();
    c.layout = Layout::S2;
    c.s2 = Groesse {
        hoehe_mm: feld_mm,
        breite_mm: feld_mm,
        beschnitt_mm: 0.0,
        sicherheitsabstand_mm: BINGO_SICHERHEIT_MM,
    };
    c.grafik_max_mm = None;
    c
}

/// Standard fuer "Anzahl Zeichen": Memory mindestens [`MEMORY_STANDARD_BLOECKE`] vollstaendig
/// gefuellte Seitenbloecke, Quiz eine volle Seite (Standard: 8 Spalten x 4 Zeilen = 32), Bingo
/// doppelt so viele Zeichen wie Felder mit Zeichen (Standard 5x5 mit Joker: 48).
pub fn standard_anzahl(cfg: &DruckConfig, art: Spielart) -> Result<usize> {
    let raster = spiel_raster(cfg, art, usize::MAX)?;
    Ok(match art {
        Spielart::Memory => MEMORY_STANDARD_BLOECKE * raster.pro_seite(),
        Spielart::Quiz => raster.pro_seite(),
        Spielart::Bingo => BingoFeld::aus(&cfg.spiel).empfohlene_zeichen(),
    })
}

/// Spaltenname wie in Tabellen: A, B ... Z, AA, AB ...
pub fn spaltenname(index: usize) -> String {
    let mut n = index + 1;
    let mut name = String::new();
    while n > 0 {
        n -= 1;
        name.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    name
}

/// Beschriftung einer Quizseite als seitengrosses SVG: Spaltenkopf (A, B ...), Zeilennummern in
/// wechselnden Farben, Zellrahmen. `erste_zeile` ist die Nummer der obersten Zeile (ab 0);
/// `zeilen` die Anzahl der gezeichneten Zeilen.
pub fn quiz_beschriftung_svg(
    layout: &BogenLayout,
    erste_zeile: usize,
    zeilen: usize,
    cfg: &DruckConfig,
    fonts: &Fonts,
) -> Result<String> {
    let family = fonts.resolve(&cfg.text.font_family)?.family;
    let mut b = SvgBuilder::new(layout.seite_w_mm, layout.seite_h_mm);
    let (x0, y0) = (layout.offset_x_mm, layout.offset_y_mm);
    let (rand_x, rand_y) = (x0 - QUIZ_BESCHRIFTUNG_MM, y0 - QUIZ_BESCHRIFTUNG_MM);
    let (zw, zh) = (layout.zeichen_w_mm, layout.zeichen_h_mm);
    b.rect_fill(rand_x, rand_y, QUIZ_BESCHRIFTUNG_MM, QUIZ_BESCHRIFTUNG_MM, QUIZ_ECKE);
    b.rect_fill(x0, rand_y, layout.spalten as f64 * zw, QUIZ_BESCHRIFTUNG_MM, QUIZ_KOPF);
    for c in 0..layout.spalten {
        b.text_fett(
            x0 + (c as f64 + 0.5) * zw,
            rand_y + QUIZ_BESCHRIFTUNG_MM / 2.0 + QUIZ_BUCHSTABE_MM * QUIZ_GRUNDLINIE_FAKTOR,
            &spaltenname(c),
            &family,
            QUIZ_BUCHSTABE_MM,
            Rgb::WEISS,
            Anker::Mitte,
        );
    }
    for r in 0..zeilen {
        let y = y0 + r as f64 * zh;
        let nr = erste_zeile + r;
        let (flaeche, schrift) = QUIZ_ZEILEN[nr % QUIZ_ZEILEN.len()];
        b.rect_fill(rand_x, y, QUIZ_BESCHRIFTUNG_MM, zh, flaeche);
        b.text_fett(
            rand_x + QUIZ_BESCHRIFTUNG_MM / 2.0,
            y + zh / 2.0 + QUIZ_ZIFFER_MM * QUIZ_GRUNDLINIE_FAKTOR,
            &(nr + 1).to_string(),
            &family,
            QUIZ_ZIFFER_MM,
            schrift,
            Anker::Mitte,
        );
        for c in 0..layout.spalten {
            b.rect_stroke(x0 + c as f64 * zw, y, zw, zh, QUIZ_ZELLRAND, QUIZ_ZELLLINIE_MM);
        }
    }
    Ok(b.finish())
}

/// Die Karten eines Zeichens. Memory/Quiz: erste und zweite Karte des Paars; Bingo: Ziehkarte
/// (erste), Eintrag der Kontrollliste (zweite) und Feld der Spielerkarte (`feld`).
struct ZeichenKarten {
    erste: Komposition,
    zweite: Komposition,
    feld: Option<Komposition>,
}

impl ZeichenKarten {
    fn alle(&self) -> impl Iterator<Item = &Komposition> {
        [&self.erste, &self.zweite].into_iter().chain(&self.feld)
    }
}

/// Ein platzierter Eintrag einer Seite.
struct Platz<'a> {
    k: &'a Komposition,
    /// Linke obere Ecke der Datei (= der Karte, da ohne Beschnitt).
    x: f64,
    y: f64,
    karte: Rect,
}

impl<'a> Platz<'a> {
    /// Karte ohne Beschnitt mit linker oberer Ecke bei (`px`, `py`).
    fn bei(k: &'a Komposition, (px, py): (f64, f64)) -> Self {
        let s = k.geometrie.schnitt;
        Platz { k, x: px - s.x, y: py - s.y, karte: Rect::new(px, py, s.w, s.h) }
    }
}

/// Bingo-spezifischer Teil eines vorbereiteten Spiels.
struct BingoTeil {
    karten: Vec<BingoKarte>,
    feld: BingoFeld,
    startwert: u32,
    seite: BingoSeite,
    zieh_layout: BogenLayout,
    kontrolle_layout: BogenLayout,
}

/// Vorbereitetes Spiel: alle Karten komponiert, Seitenplan und Raster berechnet.
pub struct Spiel {
    art: Spielart,
    cfg: DruckConfig,
    layout: BogenLayout,
    namen: Vec<String>,
    karten: Vec<ZeichenKarten>,
    plan: Vec<SeitenPlan>,
    hinweise: Vec<ZeichenHinweis>,
    bingo: Option<BingoTeil>,
}

/// Konfigurationen der Karten eines Spiels (je Kartenart).
struct KartenConfigs {
    erste: DruckConfig,
    zweite: DruckConfig,
    feld: Option<DruckConfig>,
}

impl Spiel {
    /// Komponiert alle Karten (parallel). Nicht lesbare Vorlagen werden gesammelt gemeldet.
    pub fn vorbereiten(
        art: Spielart,
        zeichen: &[SpielZeichen],
        cfg: &DruckConfig,
        fonts: &Fonts,
        cache: &GrafikCache,
    ) -> Result<Self> {
        cfg.validiert()?;
        if zeichen.is_empty() {
            return Err(Error::Config("Keine Zeichen ausgewaehlt".into()));
        }
        let layout = spiel_raster(cfg, art, zeichen.len())?;
        let mut bingo = None;
        let configs = match art {
            Spielart::Memory => {
                let c = spiel_config(cfg);
                KartenConfigs { erste: c.clone(), zweite: c, feld: None }
            }
            Spielart::Quiz => {
                let c = quiz_config(cfg, &layout);
                KartenConfigs { erste: c.clone(), zweite: c, feld: None }
            }
            Spielart::Bingo => {
                let feld = BingoFeld::aus(&cfg.spiel);
                let startwert = cfg.spiel.bingo_startwert;
                let auslosung = lose_karten(zeichen.len(), feld, cfg.spiel.bingo_karten as usize, startwert)?;
                let seite = bingo_seite(feld);
                let zieh = spiel_config(cfg);
                let kontrolle_layout = quiz_raster(cfg, zeichen.len())?;
                let configs = KartenConfigs {
                    erste: zieh.clone(),
                    zweite: quiz_config(cfg, &kontrolle_layout),
                    feld: Some(bingo_feld_config(cfg, seite.feld_mm)),
                };
                bingo = Some((
                    BingoTeil {
                        karten: auslosung.karten,
                        feld,
                        startwert,
                        seite,
                        zieh_layout: BogenLayout::berechne(&zieh)?,
                        kontrolle_layout,
                    },
                    auslosung.doppelte,
                ));
                configs
            }
        };
        let namen: Vec<String> = zeichen.iter().map(SpielZeichen::anzeigename).collect();

        let ergebnisse: Vec<Result<ZeichenKarten>> = zeichen
            .par_iter()
            .zip(&namen)
            .map(|(z, name)| zeichen_karten(art, &z.vorlage, name, &configs, fonts, cache))
            .collect();
        let mut karten = Vec::with_capacity(ergebnisse.len());
        let mut probleme = Vec::new();
        for (i, r) in ergebnisse.into_iter().enumerate() {
            match r {
                Ok(p) => karten.push(p),
                Err(e) => probleme.push(format!("#{} {}: {e}", i + 1, namen[i])),
            }
        }
        if !probleme.is_empty() {
            return Err(Error::Vorlagen(probleme));
        }

        let mut hinweise = sammle_hinweise(&karten, &namen);
        let (plan, bingo) = match bingo {
            None => (plane_seiten(art, karten.len(), layout.pro_seite()), None),
            Some((b, doppelte)) => {
                hinweise.splice(0..0, bingo_hinweise(&b, karten.len(), doppelte));
                let plan = plane_bingo(
                    b.karten.len(),
                    b.seite.karten_je_seite,
                    karten.len(),
                    b.zieh_layout.pro_seite(),
                    b.kontrolle_layout.pro_seite(),
                );
                (plan, Some(b))
            }
        };
        Ok(Self { art, cfg: configs.erste, layout, namen, karten, plan, hinweise, bingo })
    }

    pub fn art(&self) -> Spielart {
        self.art
    }

    /// Raster des Spiels (Memory: Karten, Quiz: Zellen, Bingo: Feld einer Spielerkarte).
    pub fn layout(&self) -> &BogenLayout {
        &self.layout
    }

    pub fn plan(&self) -> &[SeitenPlan] {
        &self.plan
    }

    /// Namen auf den Karten in Reihenfolge der Auswahl.
    pub fn namen(&self) -> &[String] {
        &self.namen
    }

    pub fn hinweise(&self) -> &[ZeichenHinweis] {
        &self.hinweise
    }

    pub fn anzahl_zeichen(&self) -> usize {
        self.karten.len()
    }

    /// Ausgeloste Bingo-Spielerkarten (leer bei den anderen Spielen).
    pub fn bingo_karten(&self) -> &[BingoKarte] {
        self.bingo.as_ref().map_or(&[], |b| &b.karten)
    }

    /// Komposition der Karte eines Zeichens fuer eine Seitenart.
    fn karte(&self, art: SeitenArt, zeichen: usize) -> &Komposition {
        let k = &self.karten[zeichen];
        match art {
            SeitenArt::Grafik | SeitenArt::Quiz | SeitenArt::Ziehkarten => &k.erste,
            SeitenArt::Text | SeitenArt::Loesung | SeitenArt::Kontrollliste => &k.zweite,
            SeitenArt::Spielerkarten => k.feld.as_ref().unwrap_or(&k.erste),
        }
    }

    /// Raster einer Seitenart.
    fn seiten_layout(&self, art: SeitenArt) -> &BogenLayout {
        match (&self.bingo, art) {
            (Some(b), SeitenArt::Ziehkarten) => &b.zieh_layout,
            (Some(b), SeitenArt::Kontrollliste) => &b.kontrolle_layout,
            _ => &self.layout,
        }
    }

    /// Karten zum Ausschneiden (Memory, Bingo-Ziehkarten) haben Schnittkanten; die uebrigen nicht.
    fn mit_schnittkanten(art: SeitenArt) -> bool {
        matches!(art, SeitenArt::Grafik | SeitenArt::Text | SeitenArt::Ziehkarten)
    }

    fn plaetze(&self, seite: &SeitenPlan) -> Vec<Platz<'_>> {
        if let (Some(b), SeitenArt::Spielerkarten) = (&self.bingo, seite.art) {
            let mut plaetze = Vec::new();
            for (pos, karte) in b.karten[seite.von..seite.bis].iter().enumerate() {
                for (feld, z) in karte.felder.iter().enumerate() {
                    if let Some(z) = *z {
                        plaetze.push(Platz::bei(self.karte(seite.art, z), b.seite.position(pos, feld)));
                    }
                }
            }
            return plaetze;
        }
        let layout = self.seiten_layout(seite.art);
        (seite.von..seite.bis)
            .enumerate()
            .map(|(pos, zeichen)| Platz::bei(self.karte(seite.art, zeichen), layout.position(pos)))
            .collect()
    }

    /// Seitengrosses SVG ueber den Karten: beim Memory und den Ziehkarten der Druckhinweis (die
    /// Karte muss in Endgroesse gedruckt werden), beim Quiz die Beschriftung des Rasters, beim
    /// Bingo Rahmen, Titel und Joker der Spielerkarten bzw. die Kontrollliste.
    fn seiten_svg(&self, seite: &SeitenPlan, fonts: &Fonts) -> Result<Option<String>> {
        let layout = self.seiten_layout(seite.art);
        match seite.art {
            SeitenArt::Grafik | SeitenArt::Text | SeitenArt::Ziehkarten => {
                if self.cfg.export.druckhinweis {
                    Ok(Some(druckhinweis_svg(layout.seite_w_mm, layout.seite_h_mm, &self.cfg, fonts)?))
                } else {
                    Ok(None)
                }
            }
            SeitenArt::Quiz | SeitenArt::Loesung => {
                let erste_zeile = (seite.block - 1) * layout.zeilen;
                let zeilen = seite.anzahl().div_ceil(layout.spalten);
                quiz_beschriftung_svg(layout, erste_zeile, zeilen, &self.cfg, fonts).map(Some)
            }
            SeitenArt::Spielerkarten | SeitenArt::Kontrollliste => {
                let Some(b) = &self.bingo else { return Ok(None) };
                let family = fonts.resolve(&self.cfg.text.font_family)?.family;
                Ok(Some(if seite.art == SeitenArt::Spielerkarten {
                    spielerkarten_svg(b, seite, &family)
                } else {
                    kontrollliste_svg(layout, seite, b.startwert, &family)
                }))
            }
        }
    }

    /// Vektor-PDF mit allen Seiten in der Reihenfolge des Seitenplans.
    pub fn pdf(&self, fonts: &Fonts) -> Result<Vec<u8>> {
        let svgs: Vec<Option<String>> =
            self.plan.iter().map(|seite| self.seiten_svg(seite, fonts)).collect::<Result<_>>()?;
        let mut doc = PdfDokument::new(
            fonts,
            PdfOptionen {
                titel: format!("Taktische Zeichen - {}", self.art.label()),
                ersteller: format!("{PROGRAMM} {VERSION}"),
                text_als_pfade: self.cfg.export.text_als_pfade,
            },
        );
        let mut seiten: Vec<Vec<SeitenElement>> = Vec::with_capacity(self.plan.len());
        for (seite, svg) in self.plan.iter().zip(&svgs) {
            let mut elemente = Vec::new();
            for p in self.plaetze(seite) {
                elemente.push(SeitenElement::Zeichen {
                    k: p.k,
                    x: p.x,
                    y: p.y,
                    zuschnitt: Some(p.k.geometrie.schnitt),
                });
                if Self::mit_schnittkanten(seite.art) {
                    elemente.push(SeitenElement::Rahmen {
                        r: p.karte,
                        rgb: RAHMEN_RGB,
                        dicke_pt: RAHMEN_DICKE_PT,
                    });
                }
            }
            if let Some(svg) = svg {
                elemente.push(SeitenElement::SvgSeite { svg });
            }
            seiten.push(elemente);
        }
        // Alle Grafiken und Overlays einmal parallel umwandeln, danach Seiten anhaengen
        doc.vorbereiten(seiten.iter().flatten())?;
        for (seite, elemente) in self.plan.iter().zip(&seiten) {
            let layout = self.seiten_layout(seite.art);
            doc.seite(layout.seite_w_mm, layout.seite_h_mm, None, elemente)?;
        }
        Ok(doc.finish())
    }

    /// Rendert eine Seite (Index im Seitenplan) als PNG bei `dpi`.
    pub fn vorschau_png(&self, nr: usize, fonts: &Fonts, dpi: f64) -> Result<Vec<u8>> {
        let seite = self.plan.get(nr).ok_or_else(|| {
            Error::Config(format!("Seite {} gibt es nicht ({} Seiten)", nr + 1, self.plan.len()))
        })?;
        let layout = self.seiten_layout(seite.art);
        let plaetze = self.plaetze(seite);
        let karten: Vec<SeitenKarte> =
            plaetze.iter().map(|p| SeitenKarte { k: p.k, x: p.x, y: p.y }).collect();
        let rechtecke: Vec<Rect> = if Self::mit_schnittkanten(seite.art) {
            plaetze.iter().map(|p| p.karte).collect()
        } else {
            Vec::new()
        };
        let hinweis = self.seiten_svg(seite, fonts)?;
        let pixmap = raster::rendere_seite(
            layout.seite_w_mm,
            layout.seite_h_mm,
            &karten,
            &SeitenRahmen { rechtecke: &rechtecke, rgb: RAHMEN_RGB, dicke_pt: RAHMEN_DICKE_PT },
            hinweis.as_deref(),
            fonts,
            dpi,
        )?;
        raster::png_bytes(&pixmap, dpi)
    }
}

/// Rahmen, Titel, Joker und Kartennummer der Spielerkarten einer Seite (seitengrosses SVG).
fn spielerkarten_svg(b: &BingoTeil, seite: &SeitenPlan, family: &str) -> String {
    let s = &b.seite;
    let mut svg = SvgBuilder::new(s.seite_w_mm, s.seite_h_mm);
    let gesamt = s.feld_gesamt_mm();
    for (platz, nr) in (seite.von..seite.bis).enumerate() {
        let (x0, y0) = s.position(platz, 0);
        let kopf_h = BINGO_KOPF_MM - BINGO_TITEL_LUECKE_MM;
        let kopf_y = y0 - BINGO_KOPF_MM;
        svg.rect_fill(x0, kopf_y, gesamt, kopf_h, QUIZ_KOPF);
        svg.text_fett(
            x0 + gesamt / 2.0,
            kopf_y + kopf_h / 2.0 + BINGO_TITEL_MM * QUIZ_GRUNDLINIE_FAKTOR,
            BINGO_TITEL,
            family,
            BINGO_TITEL_MM,
            Rgb::WEISS,
            Anker::Mitte,
        );
        if let Some(j) = b.feld.joker_index() {
            let (jx, jy) = s.position(platz, j);
            let schrift = s.feld_mm * BINGO_JOKER_FAKTOR;
            svg.rect_fill(jx, jy, s.feld_mm, s.feld_mm, BINGO_JOKER_FLAECHE);
            svg.text_fett(
                jx + s.feld_mm / 2.0,
                jy + s.feld_mm / 2.0 + schrift * QUIZ_GRUNDLINIE_FAKTOR,
                BINGO_JOKER,
                family,
                schrift,
                BINGO_LINIE,
                Anker::Mitte,
            );
        }
        for feld in 0..s.groesse * s.groesse {
            let (fx, fy) = s.position(platz, feld);
            svg.rect_stroke(fx, fy, s.feld_mm, s.feld_mm, BINGO_LINIE, BINGO_LINIE_MM);
        }
        svg.text(
            x0 + gesamt / 2.0,
            y0 + gesamt + BINGO_FUSS_MM * QUIZ_GRUNDLINIE_FAKTOR + BINGO_FUSS_SCHRIFT_MM,
            &format!("Karte {} von {} · Startwert {}", nr + 1, b.karten.len(), b.startwert),
            family,
            BINGO_FUSS_SCHRIFT_MM,
            BINGO_GRAU,
            Anker::Mitte,
            None,
        );
    }
    // Schnittlinie zwischen zwei Karten
    if seite.anzahl() > 1 {
        let x = s.position(1, 0).0 - (s.schritt_mm - s.feld_gesamt_mm()) / 2.0;
        svg.line(x, 0.0, x, s.seite_h_mm, BINGO_GRAU, BINGO_SCHNITT_MM);
    }
    svg.finish()
}

/// Titel und Rahmen der Kontrollliste (seitengrosses SVG).
fn kontrollliste_svg(layout: &BogenLayout, seite: &SeitenPlan, startwert: u32, family: &str) -> String {
    let mut svg = SvgBuilder::new(layout.seite_w_mm, layout.seite_h_mm);
    svg.text_fett(
        layout.offset_x_mm,
        layout.offset_y_mm - QUIZ_BESCHRIFTUNG_MM / 2.0,
        &format!(
            "Kontrollliste Bingo (Startwert {startwert}) – gezogene Zeichen abhaken · Seite {} von {}",
            seite.block, seite.bloecke
        ),
        family,
        KONTROLLE_TITEL_MM,
        BINGO_LINIE,
        Anker::Start,
    );
    for pos in 0..seite.anzahl() {
        let (x, y) = layout.position(pos);
        svg.rect_stroke(x, y, layout.zeichen_w_mm, layout.zeichen_h_mm, QUIZ_ZELLRAND, QUIZ_ZELLLINIE_MM);
    }
    svg.finish()
}

/// Hinweise zum Bingo als Ganzes: doppelte Karten oder wenige Zeichen fuer viele Felder.
fn bingo_hinweise(b: &BingoTeil, zeichen: usize, doppelte: bool) -> Vec<ZeichenHinweis> {
    let hinweis = |text: String| ZeichenHinweis {
        position: 0,
        zeichen: SPIEL_HINWEIS_NAME.into(),
        hinweis: Hinweis { art: HinweisArt::SpielKarten, text },
    };
    let mut liste = Vec::new();
    if doppelte {
        liste.push(hinweis(format!(
            "Es gibt gleiche Spielerkarten: Mit {zeichen} Zeichen lassen sich nicht {} verschiedene Karten losen.",
            b.karten.len()
        )));
    }
    let empfohlen = b.feld.empfohlene_zeichen();
    if zeichen < empfohlen {
        liste.push(hinweis(format!(
            "Mit {zeichen} Zeichen ähneln sich die Spielerkarten stark. Empfohlen sind mindestens {empfohlen}."
        )));
    }
    liste
}

/// Komponiert die Karten eines Zeichens.
fn zeichen_karten(
    art: Spielart,
    vorlage: &VorlageRef,
    name: &str,
    c: &KartenConfigs,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> Result<ZeichenKarten> {
    use crate::job::komponiere;
    let nur_grafik = |position: GrafikPosition| ZeichenSpec {
        vorlage: vorlage.clone(),
        modus: Modus::OhneText,
        grafik_position: position,
        ..Default::default()
    };
    let mit_name = |vorlage: VorlageRef| ZeichenSpec {
        vorlage,
        modus: Modus::Dateiname,
        text: Some(name.to_string()),
        ..Default::default()
    };
    // Textkarte ohne Grafik: leere Blanko-Vorlage, nur der Name (mittig)
    let textkarte = |cfg: &DruckConfig| {
        komponiere(
            &mit_name(VorlageRef::Blanko { blanko: BlankoArt::S1Leer }),
            cfg,
            fonts,
            cache,
            ComposeOptionen { text_mittig: true, ..Default::default() },
        )
    };
    let grafik_und_name = |cfg: &DruckConfig| {
        komponiere(&mit_name(vorlage.clone()), cfg, fonts, cache, ComposeOptionen::default())
    };
    match art {
        Spielart::Memory => Ok(ZeichenKarten {
            erste: komponiere(
                &nur_grafik(GrafikPosition::Mittig),
                &c.erste,
                fonts,
                cache,
                ComposeOptionen::default(),
            )?,
            zweite: textkarte(&c.zweite)?,
            feld: None,
        }),
        Spielart::Quiz => Ok(ZeichenKarten {
            // Gleiche Grafikgroesse und -position wie auf der Loesungsseite
            erste: komponiere(
                &nur_grafik(GrafikPosition::Oben),
                &c.erste,
                fonts,
                cache,
                ComposeOptionen { textplatz_freihalten: true, ..Default::default() },
            )?,
            zweite: grafik_und_name(&c.zweite)?,
            feld: None,
        }),
        Spielart::Bingo => {
            let feld_cfg = c.feld.as_ref().unwrap_or(&c.erste);
            Ok(ZeichenKarten {
                erste: textkarte(&c.erste)?,
                zweite: grafik_und_name(&c.zweite)?,
                feld: Some(komponiere(
                    &nur_grafik(GrafikPosition::Mittig),
                    feld_cfg,
                    fonts,
                    cache,
                    ComposeOptionen::default(),
                )?),
            })
        }
    }
}

/// Hinweise aller Karten je Zeichen; gleiche Hinweise und der Schrift-Fallback nur einmal.
fn sammle_hinweise(karten: &[ZeichenKarten], namen: &[String]) -> Vec<ZeichenHinweis> {
    let mut gesehen = HashSet::new();
    let mut fallback_gemeldet = false;
    let mut hinweise = Vec::new();
    for (i, (karte, name)) in karten.iter().zip(namen).enumerate() {
        for h in karte.alle().flat_map(|k| &k.hinweise) {
            if h.art == HinweisArt::SchriftFallback && std::mem::replace(&mut fallback_gemeldet, true) {
                continue;
            }
            if gesehen.insert((i, h.text.clone())) {
                hinweise.push(ZeichenHinweis { position: i + 1, zeichen: name.clone(), hinweis: h.clone() });
            }
        }
    }
    hinweise
}

/// Fuehrt einen Spiel-Export aus: ein PDF mit allen Seiten im Unterordner mit Zeitstempel.
pub fn exportiere_spiel(
    auftrag: &SpielAuftrag,
    fonts: &Fonts,
    cache: &GrafikCache,
    fortschritt: &dyn Fortschritt,
) -> Result<ExportBericht> {
    let start = Instant::now();
    log::info!(
        "Spiel-Export gestartet: {:?}, {} Zeichen, Ziel {}",
        auftrag.art,
        auftrag.zeichen.len(),
        auftrag.ziel_ordner.display()
    );
    let spiel = Spiel::vorbereiten(auftrag.art, &auftrag.zeichen, &auftrag.config, fonts, cache)?;
    fortschritt.melde(1, EXPORT_SCHRITTE, "Karten vorbereitet");
    if fortschritt.abgebrochen() {
        return Err(Error::Cancelled);
    }
    let pdf = spiel.pdf(fonts)?;
    fortschritt.melde(2, EXPORT_SCHRITTE, "PDF erstellt");
    if fortschritt.abgebrochen() {
        return Err(Error::Cancelled);
    }

    let jetzt = chrono::Local::now();
    let zeitstempel = jetzt.format("%Y-%m-%d_%H-%M").to_string();
    let kurz = auftrag.art.kurzname();
    let anzahl = spiel.anzahl_zeichen();
    let ordner =
        eindeutiger_ordner(&auftrag.ziel_ordner, &format!("{zeitstempel}_Spiel_{kurz}_{anzahl}_Zeichen"));
    std::fs::create_dir_all(&ordner).map_err(|e| Error::io(&ordner, e))?;
    let datei = ordner.join(format!("{zeitstempel}_{kurz}_{anzahl}_Zeichen.pdf"));
    std::fs::write(&datei, pdf).map_err(|e| Error::io(&datei, e))?;
    let bericht_datei = if spiel.hinweise().is_empty() {
        None
    } else {
        Some(schreibe_bericht(
            &ordner,
            spiel.hinweise(),
            &jetzt.format("%d.%m.%Y %H:%M").to_string(),
            POSITION_PROJEKT,
        )?)
    };
    let session = SpielSession { format: SESSION_FORMAT, version: SESSION_VERSION, auftrag };
    let session_datei = ordner.join(format!("{zeitstempel}_{kurz}_{anzahl}_Zeichen{SESSION_ENDUNG}"));
    let json = serde_json::to_string_pretty(&session).map_err(|e| Error::Config(e.to_string()))?;
    std::fs::write(&session_datei, json).map_err(|e| Error::io(&session_datei, e))?;
    fortschritt.melde(EXPORT_SCHRITTE, EXPORT_SCHRITTE, "Dateien geschrieben");
    let dauer_ms = start.elapsed().as_millis();
    log::info!("Spiel-Export fertig: {} Seiten, {dauer_ms} ms -> {}", spiel.plan().len(), ordner.display());
    Ok(ExportBericht {
        ordner,
        dateien: vec![datei],
        anzahl_zeichen: anzahl,
        anzahl_seiten: spiel.plan().len(),
        hinweise: spiel.hinweise().to_vec(),
        bericht_datei,
        session_datei: Some(session_datei),
        dauer_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seitenplan_wechselt_je_block() {
        let plan = plane_seiten(Spielart::Memory, 25, 20);
        let arten: Vec<SeitenArt> = plan.iter().map(|p| p.art).collect();
        assert_eq!(arten, [SeitenArt::Grafik, SeitenArt::Text, SeitenArt::Grafik, SeitenArt::Text]);
        assert_eq!((plan[0].von, plan[0].bis), (0, 20));
        assert_eq!((plan[1].von, plan[1].bis), (0, 20), "Textseite liegt zur Grafikseite");
        assert_eq!((plan[2].von, plan[2].bis), (20, 25));
        assert_eq!(plan[3].beschriftung(), "Textkarten 2 von 2");

        let quiz = plane_seiten(Spielart::Quiz, 3, 20);
        assert_eq!(quiz.len(), 2);
        assert_eq!(quiz[0].art, SeitenArt::Quiz);
        assert_eq!(quiz[1].beschriftung(), "Lösungsseite 1 von 1");
        assert!(plane_seiten(Spielart::Quiz, 0, 20).is_empty());
    }

    #[test]
    fn anzeigename_nimmt_korrektur_oder_dateiname() {
        let vorlage = VorlageRef::Datei { pfad: PathBuf::from("/x/Fuehrungs_trupp.svg") };
        let z = SpielZeichen { vorlage: vorlage.clone(), name: None };
        assert_eq!(z.anzeigename(), "Fuehrungs trupp");
        let z = SpielZeichen { vorlage: vorlage.clone(), name: Some("  ".into()) };
        assert_eq!(z.anzeigename(), "Fuehrungs trupp");
        let z = SpielZeichen { vorlage, name: Some(" Führungstrupp ".into()) };
        assert_eq!(z.anzeigename(), "Führungstrupp");
    }

    #[test]
    fn standard_raster_hat_20_karten_je_seite() {
        let l = spiel_raster(&DruckConfig::default(), Spielart::Memory, 0).unwrap();
        assert_eq!((l.spalten, l.zeilen), (4, 5));
        assert!(!l.querformat);
        assert_eq!(l.pro_seite(), 20);
    }

    #[test]
    fn zu_grosse_karte_passt_nicht_auf_a4() {
        let mut cfg = DruckConfig::default();
        cfg.spiel.karte_mm = 190.0;
        cfg.spiel.rand_mm = 40.0;
        assert!(spiel_raster(&cfg, Spielart::Memory, 0).is_err());
        cfg.spiel.karte_mm = 500.0;
        assert!(!cfg.pruefe().is_empty());
    }

    #[test]
    fn quiz_standard_ist_8_spalten_x_4_zeilen() {
        let cfg = DruckConfig::default();
        let l = quiz_raster(&cfg, 32).unwrap();
        assert_eq!((l.spalten, l.zeilen), (8, 4));
        assert!(l.querformat);
        assert!((l.zeichen_w_mm - 33.125).abs() < 1e-9, "{}", l.zeichen_w_mm);
        assert!((l.zeichen_h_mm - 44.5).abs() < 1e-9, "{}", l.zeichen_h_mm);
        assert_eq!(standard_anzahl(&cfg, Spielart::Quiz).unwrap(), 32);
        // Memory: zwei voll gefuellte Seitenbloecke zu je 20 Zeichen
        assert_eq!(standard_anzahl(&cfg, Spielart::Memory).unwrap(), 40);
    }

    #[test]
    fn quiz_mehr_zeilen_als_passen_kommen_auf_folgeseiten() {
        let cfg = DruckConfig::default();
        let l = quiz_raster(&cfg, 40).unwrap();
        assert_eq!(l.zeilen, 4, "5 Zeilen passen nicht mit genug Hoehe pro Zelle");
        let plan = plane_seiten(Spielart::Quiz, 40, l.pro_seite());
        assert_eq!(plan.len(), 4);
        assert_eq!((plan[0].von, plan[0].bis), (0, 32));
        assert_eq!((plan[2].von, plan[2].bis), (32, 40));
    }

    #[test]
    fn quiz_wenige_zeichen_geben_nicht_zu_hohe_zellen() {
        let l = quiz_raster(&DruckConfig::default(), 10).unwrap();
        assert_eq!((l.spalten, l.zeilen), (8, 2));
        assert!(l.zeichen_h_mm <= l.zeichen_w_mm * QUIZ_ZELLE_MAX_FAKTOR + 1e-9);
    }

    #[test]
    fn quiz_spalten_sind_auf_12_begrenzt() {
        let mut cfg = DruckConfig::default();
        cfg.spiel.quiz_spalten = 12;
        let l = quiz_raster(&cfg, usize::MAX).unwrap();
        assert_eq!(l.spalten, 12);
        assert!(l.zeilen >= 5, "bei schmalen Zellen passen mehr Zeilen: {}", l.zeilen);
        cfg.spiel.quiz_spalten = 13;
        assert!(!cfg.pruefe().is_empty());
        assert!(quiz_raster(&cfg, 10).is_err());
        cfg.spiel.quiz_spalten = 0;
        assert!(!cfg.pruefe().is_empty());
    }

    #[test]
    fn bingo_5x5_einzeln_hoch_kleinere_zu_zweit_quer() {
        let fuenf = bingo_seite(BingoFeld { groesse: 5, joker: true });
        assert_eq!(fuenf.karten_je_seite, 1);
        assert!(fuenf.seite_h_mm > fuenf.seite_w_mm);
        assert!((fuenf.feld_mm - 38.0).abs() < 1e-9, "{}", fuenf.feld_mm);
        let vier = bingo_seite(BingoFeld { groesse: 4, joker: false });
        assert_eq!(vier.karten_je_seite, 2);
        assert!(vier.seite_w_mm > vier.seite_h_mm);
        for s in [fuenf, vier, bingo_seite(BingoFeld { groesse: 3, joker: true })] {
            // Alle Karten liegen samt Kopf und Fuss innerhalb des Seitenrands
            let (x_ende, _) = s.position(s.karten_je_seite - 1, 0);
            assert!(x_ende + s.feld_gesamt_mm() <= s.seite_w_mm - BINGO_RAND_MM + 1e-9);
            assert!(s.x0_mm >= BINGO_RAND_MM - 1e-9);
            assert!(s.y0_mm - BINGO_KOPF_MM >= BINGO_RAND_MM - 1e-9);
            assert!(s.y0_mm + s.feld_gesamt_mm() + BINGO_FUSS_MM <= s.seite_h_mm - BINGO_RAND_MM + 1e-9);
        }
    }

    #[test]
    fn bingo_seitenplan_und_standard() {
        let plan = plane_bingo(3, 2, 30, 20, 32);
        let arten: Vec<SeitenArt> = plan.iter().map(|p| p.art).collect();
        assert_eq!(
            arten,
            [
                SeitenArt::Spielerkarten,
                SeitenArt::Spielerkarten,
                SeitenArt::Ziehkarten,
                SeitenArt::Ziehkarten,
                SeitenArt::Kontrollliste
            ]
        );
        assert_eq!((plan[1].von, plan[1].bis), (2, 3));
        assert_eq!(plan[3].beschriftung(), "Ziehkarten 2 von 2");
        let cfg = DruckConfig::default();
        assert_eq!(standard_anzahl(&cfg, Spielart::Bingo).unwrap(), 48);
        let l = spiel_raster(&cfg, Spielart::Bingo, 0).unwrap();
        assert_eq!((l.spalten, l.zeilen), (5, 5));
    }

    #[test]
    fn spaltennamen_wie_in_tabellen() {
        let namen: Vec<String> = [0, 1, 7, 25, 26, 27, 51, 52].map(spaltenname).into();
        assert_eq!(namen, ["A", "B", "H", "Z", "AA", "AB", "AZ", "BA"]);
    }
}
