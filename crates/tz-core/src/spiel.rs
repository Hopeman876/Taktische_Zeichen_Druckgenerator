//! Spiele: Taktisches Zeichen Memory und Quiz.
//!
//! Beide Spiele bestehen aus **Kartenpaaren**, je Zeichen zwei Kompositionen gleicher Groesse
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

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::compose::{ComposeOptionen, HinweisArt, Komposition, ZeichenSpec};
use crate::config::{DruckConfig, Groesse, Layout};
use crate::error::{Error, Result};
use crate::export::bogen::{BogenLayout, A4_KURZ_MM, A4_LANG_MM};
use crate::export::pdf::{PdfDokument, PdfOptionen, SeitenElement};
use crate::export::raster::{self, SeitenKarte, SeitenRahmen};
use crate::fonts::Fonts;
use crate::geometry::Rect;
use crate::job::{
    druckhinweis_svg, eindeutiger_ordner, schreibe_bericht, ExportBericht, Fortschritt, GrafikCache,
    ZeichenHinweis, PROGRAMM, VERSION,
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

/// Die beiden Spiele.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spielart {
    Memory,
    Quiz,
}

/// Beschreibung eines Spiels fuer die Oberflaeche.
#[derive(Debug, Clone, Serialize)]
pub struct SpielInfo {
    pub id: Spielart,
    pub label: &'static str,
    pub beschreibung: &'static str,
}

impl Spielart {
    pub const ALLE: [Spielart; 2] = [Spielart::Memory, Spielart::Quiz];

    pub fn label(self) -> &'static str {
        match self {
            Spielart::Memory => "Taktisches Zeichen Memory",
            Spielart::Quiz => "Taktisches Zeichen Quiz",
        }
    }

    /// Kurzname fuer Ordner- und Dateinamen.
    pub fn kurzname(self) -> &'static str {
        match self {
            Spielart::Memory => "Memory",
            Spielart::Quiz => "Quiz",
        }
    }

    pub fn beschreibung(self) -> &'static str {
        match self {
            Spielart::Memory => {
                "Je Zeichen zwei Karten zum Ausschneiden: eine mit der Grafik, eine mit dem Namen. \
                 Grafik- und Textseiten wechseln sich ab."
            }
            Spielart::Quiz => {
                "A4 quer im Raster mit Spalten (A, B, …) und Zeilen (1, 2, …): Quizseite mit den Grafiken und \
                 eine gleich angeordnete Lösungsseite mit den Namen. Die Seiten werden nicht zerschnitten."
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
}

impl SeitenArt {
    pub fn label(self) -> &'static str {
        match self {
            SeitenArt::Grafik => "Grafikkarten",
            SeitenArt::Text => "Textkarten",
            SeitenArt::Quiz => "Quizseite",
            SeitenArt::Loesung => "Lösungsseite",
        }
    }
}

/// Eine Seite des Spiels: welche Zeichen (Bereich `von..bis` der Auswahl) auf ihr liegen.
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
pub fn plane_seiten(art: Spielart, anzahl: usize, pro_seite: usize) -> Vec<SeitenPlan> {
    let (erste, zweite) = match art {
        Spielart::Memory => (SeitenArt::Grafik, SeitenArt::Text),
        Spielart::Quiz => (SeitenArt::Quiz, SeitenArt::Loesung),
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
pub fn spiel_raster(cfg: &DruckConfig, art: Spielart, anzahl: usize) -> Result<BogenLayout> {
    match art {
        Spielart::Memory => BogenLayout::berechne(&spiel_config(cfg)),
        Spielart::Quiz => quiz_raster(cfg, anzahl),
    }
}

/// Standard fuer "Anzahl Zeichen": Memory mindestens [`MEMORY_STANDARD_BLOECKE`] vollstaendig
/// gefuellte Seitenbloecke, Quiz eine volle Seite (Standard: 8 Spalten x 4 Zeilen = 32).
pub fn standard_anzahl(cfg: &DruckConfig, art: Spielart) -> Result<usize> {
    let raster = spiel_raster(cfg, art, usize::MAX)?;
    Ok(match art {
        Spielart::Memory => MEMORY_STANDARD_BLOECKE * raster.pro_seite(),
        Spielart::Quiz => raster.pro_seite(),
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

/// Die zwei Karten eines Zeichens.
struct KartenPaar {
    erste: Komposition,
    zweite: Komposition,
}

/// Ein platzierter Eintrag einer Seite.
struct Platz<'a> {
    k: &'a Komposition,
    /// Linke obere Ecke der Datei (= der Karte, da ohne Beschnitt).
    x: f64,
    y: f64,
    karte: Rect,
}

/// Vorbereitetes Spiel: alle Karten komponiert, Seitenplan und Raster berechnet.
pub struct Spiel {
    art: Spielart,
    cfg: DruckConfig,
    layout: BogenLayout,
    namen: Vec<String>,
    karten: Vec<KartenPaar>,
    plan: Vec<SeitenPlan>,
    hinweise: Vec<ZeichenHinweis>,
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
        let cfg = match art {
            Spielart::Memory => spiel_config(cfg),
            Spielart::Quiz => quiz_config(cfg, &layout),
        };
        let namen: Vec<String> = zeichen.iter().map(SpielZeichen::anzeigename).collect();

        let ergebnisse: Vec<Result<KartenPaar>> = zeichen
            .par_iter()
            .zip(&namen)
            .map(|(z, name)| karten_paar(art, &z.vorlage, name, &cfg, fonts, cache))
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

        let hinweise = sammle_hinweise(&karten, &namen);
        let plan = plane_seiten(art, karten.len(), layout.pro_seite());
        Ok(Self { art, cfg, layout, namen, karten, plan, hinweise })
    }

    pub fn art(&self) -> Spielart {
        self.art
    }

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

    /// Komposition der Karte eines Zeichens fuer eine Seitenart.
    fn karte(&self, art: SeitenArt, zeichen: usize) -> &Komposition {
        let paar = &self.karten[zeichen];
        match art {
            SeitenArt::Grafik | SeitenArt::Quiz => &paar.erste,
            SeitenArt::Text | SeitenArt::Loesung => &paar.zweite,
        }
    }

    /// Memory-Karten werden ausgeschnitten und haben Schnittkanten; Quizseiten nicht.
    fn mit_schnittkanten(&self) -> bool {
        self.art == Spielart::Memory
    }

    fn plaetze(&self, seite: &SeitenPlan) -> Vec<Platz<'_>> {
        (seite.von..seite.bis)
            .enumerate()
            .map(|(pos, zeichen)| {
                let k = self.karte(seite.art, zeichen);
                let (px, py) = self.layout.position(pos);
                let s = k.geometrie.schnitt;
                Platz { k, x: px - s.x, y: py - s.y, karte: Rect::new(px, py, s.w, s.h) }
            })
            .collect()
    }

    /// Seitengrosses SVG ueber den Karten: beim Memory der Druckhinweis (die Karte muss in
    /// Endgroesse gedruckt werden), beim Quiz die Beschriftung des Rasters.
    fn seiten_svg(&self, seite: &SeitenPlan, fonts: &Fonts) -> Result<Option<String>> {
        match self.art {
            Spielart::Memory if self.cfg.export.druckhinweis => {
                Ok(Some(druckhinweis_svg(self.layout.seite_w_mm, self.layout.seite_h_mm, &self.cfg, fonts)?))
            }
            Spielart::Memory => Ok(None),
            Spielart::Quiz => {
                let erste_zeile = (seite.block - 1) * self.layout.zeilen;
                let zeilen = seite.anzahl().div_ceil(self.layout.spalten);
                quiz_beschriftung_svg(&self.layout, erste_zeile, zeilen, &self.cfg, fonts).map(Some)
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
                if self.mit_schnittkanten() {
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
        for elemente in &seiten {
            doc.seite(self.layout.seite_w_mm, self.layout.seite_h_mm, None, elemente)?;
        }
        Ok(doc.finish())
    }

    /// Rendert eine Seite (Index im Seitenplan) als PNG bei `dpi`.
    pub fn vorschau_png(&self, nr: usize, fonts: &Fonts, dpi: f64) -> Result<Vec<u8>> {
        let seite = self.plan.get(nr).ok_or_else(|| {
            Error::Config(format!("Seite {} gibt es nicht ({} Seiten)", nr + 1, self.plan.len()))
        })?;
        let plaetze = self.plaetze(seite);
        let karten: Vec<SeitenKarte> =
            plaetze.iter().map(|p| SeitenKarte { k: p.k, x: p.x, y: p.y }).collect();
        let rechtecke: Vec<Rect> =
            if self.mit_schnittkanten() { plaetze.iter().map(|p| p.karte).collect() } else { Vec::new() };
        let hinweis = self.seiten_svg(seite, fonts)?;
        let pixmap = raster::rendere_seite(
            self.layout.seite_w_mm,
            self.layout.seite_h_mm,
            &karten,
            &SeitenRahmen { rechtecke: &rechtecke, rgb: RAHMEN_RGB, dicke_pt: RAHMEN_DICKE_PT },
            hinweis.as_deref(),
            fonts,
            dpi,
        )?;
        raster::png_bytes(&pixmap, dpi)
    }
}

/// Komponiert beide Karten eines Zeichens.
fn karten_paar(
    art: Spielart,
    vorlage: &VorlageRef,
    name: &str,
    cfg: &DruckConfig,
    fonts: &Fonts,
    cache: &GrafikCache,
) -> Result<KartenPaar> {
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
    match art {
        Spielart::Memory => Ok(KartenPaar {
            erste: komponiere(
                &nur_grafik(GrafikPosition::Mittig),
                cfg,
                fonts,
                cache,
                ComposeOptionen::default(),
            )?,
            // Textkarte ohne Grafik: leere Blanko-Vorlage, nur der Name (mittig)
            zweite: komponiere(
                &mit_name(VorlageRef::Blanko { blanko: BlankoArt::S1Leer }),
                cfg,
                fonts,
                cache,
                ComposeOptionen { text_mittig: true, ..Default::default() },
            )?,
        }),
        Spielart::Quiz => Ok(KartenPaar {
            // Gleiche Grafikgroesse und -position wie auf der Loesungsseite
            erste: komponiere(
                &nur_grafik(GrafikPosition::Oben),
                cfg,
                fonts,
                cache,
                ComposeOptionen { textplatz_freihalten: true, ..Default::default() },
            )?,
            zweite: komponiere(&mit_name(vorlage.clone()), cfg, fonts, cache, ComposeOptionen::default())?,
        }),
    }
}

/// Hinweise beider Karten je Zeichen; gleiche Hinweise und der Schrift-Fallback nur einmal.
fn sammle_hinweise(karten: &[KartenPaar], namen: &[String]) -> Vec<ZeichenHinweis> {
    let mut gesehen = HashSet::new();
    let mut fallback_gemeldet = false;
    let mut hinweise = Vec::new();
    for (i, (paar, name)) in karten.iter().zip(namen).enumerate() {
        for h in paar.erste.hinweise.iter().chain(&paar.zweite.hinweise) {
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
        Some(schreibe_bericht(&ordner, spiel.hinweise(), &jetzt.format("%d.%m.%Y %H:%M").to_string())?)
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
    fn spaltennamen_wie_in_tabellen() {
        let namen: Vec<String> = [0, 1, 7, 25, 26, 27, 51, 52].map(spaltenname).into();
        assert_eq!(namen, ["A", "B", "H", "Z", "AA", "AB", "AZ", "BA"]);
    }
}
