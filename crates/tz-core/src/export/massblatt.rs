//! Massblatt: erste Seite jedes Exports.
//!
//! Zeigt ein Zeichen in Originalgroesse mit Beschnitt-, Schnitt- und Sicherheitslinien,
//! Bemassung und Kontrollmass. Es dient zur Abstimmung mit der Druckerei: Dort ist auf einen
//! Blick sichtbar, wie gross die Zeichen tatsaechlich werden.

use crate::compose::Komposition;
use crate::config::{DruckConfig, Layout};
use crate::error::Result;
use crate::export::bogen::{A4_KURZ_MM, A4_LANG_MM};
use crate::export::pdf::{PdfDokument, SeitenElement};
use crate::export::raster::{self, SeitenKarte, SeitenRahmen};
use crate::fonts::Fonts;
use crate::svg::{Anker, Rgb, SvgBuilder};

/// Seitenrand des Massblatts in mm.
const RAND_MM: f64 = 15.0;
/// Schriftgroessen in mm.
const TITEL_MM: f64 = 5.5;
const TEXT_MM: f64 = 3.4;
const KLEIN_MM: f64 = 2.8;
/// Hoehe des Titelblocks (Titel + zwei Hinweiszeilen) in mm.
const TITELBLOCK_MM: f64 = 20.0;
/// Zeilenabstand im Titelblock und in der Legende in mm.
const ZEILE_KLEIN_MM: f64 = 5.0;
const ZEILE_LEGENDE_MM: f64 = 6.5;
/// Abstand der Masslinien zum Zeichen in mm und Laenge der Endstriche.
const MASSLINIE_ABSTAND_MM: f64 = 5.0;
const MASSLINIE_TICK_MM: f64 = 1.5;
const MASSLINIE_DICKE_MM: f64 = 0.25;
/// Platz rechts vom Zeichen fuer die Hoehenangabe in mm.
const MASS_RECHTS_MM: f64 = 30.0;
/// Platz oberhalb des Zeichens fuer die Breitenangabe in mm.
const MASS_OBEN_MM: f64 = 12.0;
/// Laenge der Farbmuster in der Legende und Abstand zum Text in mm.
const MUSTER_MM: f64 = 12.0;
const MUSTER_ABSTAND_MM: f64 = 3.0;
const MUSTER_DICKE_MM: f64 = 0.5;
/// Kontrollmass (Lineal) in mm und Teilung der Striche.
const KONTROLL_MM: f64 = 100.0;
const KONTROLL_TEILUNG_MM: f64 = 10.0;
const KONTROLL_TICK_MM: f64 = 3.0;
/// Mindestbreite fuer Legende und Lineal in mm.
const MIN_BREITE_MM: f64 = 2.0 * RAND_MM + KONTROLL_MM + 60.0;
/// Abstand zwischen Zeichen und Legende sowie Legende und Lineal in mm.
const BLOCK_ABSTAND_MM: f64 = 14.0;
/// Grau fuer Nebentexte.
const TEXT_GRAU: Rgb = Rgb(90, 90, 90);

/// Berechnete Seite: Groesse, Position des Zeichens und Beschriftungs-SVG.
#[derive(Debug, Clone)]
pub struct Massblatt {
    pub seite_w_mm: f64,
    pub seite_h_mm: f64,
    /// Linke obere Ecke der Zeichendatei (inkl. Beschnitt) auf der Seite.
    pub x: f64,
    pub y: f64,
    /// Seitengrosses SVG mit Titel, Bemassung, Legende und Kontrollmass.
    pub svg: String,
}

/// Zahl mit einer Nachkommastelle und Dezimalkomma.
fn mm(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

/// Legendenzeile: Farbe der Linie und Text.
struct Legende {
    farbe: Rgb,
    text: String,
}

fn legende(cfg: &DruckConfig, k: &Komposition) -> Vec<Legende> {
    let g = cfg.groesse();
    let geo = &k.geometrie;
    let mut zeilen = vec![
        Legende {
            farbe: Rgb::BESCHNITT,
            text: format!(
                "Beschnitt (Dateigröße): {} × {} mm – Zugabe {} mm je Seite, wird abgeschnitten",
                mm(geo.datei.w),
                mm(geo.datei.h),
                mm(g.beschnitt_mm)
            ),
        },
        Legende {
            farbe: Rgb::SCHNITT,
            text: format!(
                "Schnitt (fertiges Zeichen, Endformat): {} × {} mm",
                mm(g.breite_mm),
                mm(g.hoehe_mm)
            ),
        },
        Legende {
            farbe: Rgb::SICHERHEIT,
            text: format!(
                "Inhaltsbereich für Grafik und Text: {} × {} mm – Sicherheitsabstand {} mm",
                mm(geo.inhalt.w),
                mm(geo.inhalt.h),
                mm(g.sicherheitsabstand_mm)
            ),
        },
    ];
    if cfg.layout == Layout::S1 {
        let links = geo.inhalt.w * cfg.s1.links_prozent / 100.0;
        zeilen.push(Legende {
            farbe: Rgb::S1_TRENNLINIE,
            text: format!(
                "Trennlinie S1: links {} mm (Grafik + Text), rechts {} mm (Schreiblinien)",
                mm(links),
                mm(geo.inhalt.w - links)
            ),
        });
    }
    zeilen
}

/// Berechnet das Massblatt fuer die Beispiel-Komposition `k` (mit eingezeichneten Linien).
pub fn berechne(k: &Komposition, titel: &str, cfg: &DruckConfig, fonts: &Fonts) -> Result<Massblatt> {
    let face = fonts.resolve(&cfg.text.font_family)?;
    let geo = &k.geometrie;
    let g = cfg.groesse();
    let eintraege = legende(cfg, k);

    // Zeichen links oben unter dem Titelblock; rechts und oben bleibt Platz fuer die Bemassung.
    let x = RAND_MM;
    let y = RAND_MM + TITELBLOCK_MM + MASS_OBEN_MM;
    let legende_y = y + geo.datei.h + BLOCK_ABSTAND_MM;
    let lineal_y = legende_y + (eintraege.len() as f64 + 1.0) * ZEILE_LEGENDE_MM + BLOCK_ABSTAND_MM;
    let benoetigt_w = (x + geo.datei.w + MASS_RECHTS_MM + RAND_MM).max(MIN_BREITE_MM);
    let benoetigt_h = lineal_y + KONTROLL_TICK_MM + ZEILE_KLEIN_MM + RAND_MM;

    // A4 hoch, sonst A4 quer, sonst genau so gross wie noetig
    let (seite_w, seite_h) = if benoetigt_w <= A4_KURZ_MM && benoetigt_h <= A4_LANG_MM {
        (A4_KURZ_MM, A4_LANG_MM)
    } else if benoetigt_w <= A4_LANG_MM && benoetigt_h <= A4_KURZ_MM {
        (A4_LANG_MM, A4_KURZ_MM)
    } else {
        (benoetigt_w.max(A4_KURZ_MM), benoetigt_h.max(A4_LANG_MM))
    };

    let mut b = SvgBuilder::new(seite_w, seite_h);
    let fam = face.family.clone();
    let text = |b: &mut SvgBuilder, px: f64, py: f64, t: &str, groesse: f64, farbe: Rgb, anker: Anker| {
        b.text(px, py, t, &fam, groesse, farbe, anker, None);
    };

    // Titelblock
    text(
        &mut b,
        RAND_MM,
        RAND_MM + TITEL_MM,
        "Maßblatt – Originalgröße (100 %)",
        TITEL_MM,
        Rgb::SCHWARZ,
        Anker::Start,
    );
    let untertitel = format!(
        "Zeichen: {titel} · Layout {} · Endformat {} × {} mm",
        if cfg.layout == Layout::S1 { "S1 (Doppelschild)" } else { "S2 (Einzelschild)" },
        mm(g.breite_mm),
        mm(g.hoehe_mm)
    );
    let y1 = RAND_MM + TITEL_MM + ZEILE_KLEIN_MM + 1.0;
    text(&mut b, RAND_MM, y1, &untertitel, TEXT_MM, Rgb::SCHWARZ, Anker::Start);
    text(
        &mut b,
        RAND_MM,
        y1 + ZEILE_KLEIN_MM,
        "Beim Drucken „Tatsächliche Größe“ (100 %) wählen und das Kontrollmaß unten nachmessen.",
        KLEIN_MM,
        TEXT_GRAU,
        Anker::Start,
    );

    // Bemassung: Breite oberhalb, Hoehe rechts - jeweils auf den Schnitt (Endformat) bezogen
    let s = geo.schnitt;
    let (sx0, sx1) = (x + s.x, x + s.right());
    let (sy0, sy1) = (y + s.y, y + s.bottom());
    let breite_y = y - MASSLINIE_ABSTAND_MM;
    b.line(sx0, breite_y, sx1, breite_y, Rgb::SCHNITT, MASSLINIE_DICKE_MM);
    for px in [sx0, sx1] {
        b.line(
            px,
            breite_y - MASSLINIE_TICK_MM,
            px,
            breite_y + MASSLINIE_TICK_MM,
            Rgb::SCHNITT,
            MASSLINIE_DICKE_MM,
        );
    }
    text(
        &mut b,
        (sx0 + sx1) / 2.0,
        breite_y - MASSLINIE_TICK_MM - 1.0,
        &format!("{} mm", mm(g.breite_mm)),
        TEXT_MM,
        Rgb::SCHNITT,
        Anker::Mitte,
    );
    let hoehe_x = x + geo.datei.w + MASSLINIE_ABSTAND_MM;
    b.line(hoehe_x, sy0, hoehe_x, sy1, Rgb::SCHNITT, MASSLINIE_DICKE_MM);
    for py in [sy0, sy1] {
        b.line(
            hoehe_x - MASSLINIE_TICK_MM,
            py,
            hoehe_x + MASSLINIE_TICK_MM,
            py,
            Rgb::SCHNITT,
            MASSLINIE_DICKE_MM,
        );
    }
    text(
        &mut b,
        hoehe_x + MASSLINIE_TICK_MM + 1.5,
        (sy0 + sy1) / 2.0 + TEXT_MM / 3.0,
        &format!("{} mm", mm(g.hoehe_mm)),
        TEXT_MM,
        Rgb::SCHNITT,
        Anker::Start,
    );

    // Legende
    for (i, e) in eintraege.iter().enumerate() {
        let ly = legende_y + i as f64 * ZEILE_LEGENDE_MM;
        b.line(
            RAND_MM,
            ly - TEXT_MM / 3.0,
            RAND_MM + MUSTER_MM,
            ly - TEXT_MM / 3.0,
            e.farbe,
            MUSTER_DICKE_MM,
        );
        text(
            &mut b,
            RAND_MM + MUSTER_MM + MUSTER_ABSTAND_MM,
            ly,
            &e.text,
            TEXT_MM,
            Rgb::SCHWARZ,
            Anker::Start,
        );
    }
    let schrift = format!("Schrift: {}, {} pt", cfg.text.font_family, cfg.text.font_size_pt);
    let ly = legende_y + eintraege.len() as f64 * ZEILE_LEGENDE_MM;
    text(&mut b, RAND_MM, ly, &schrift, TEXT_MM, TEXT_GRAU, Anker::Start);

    // Kontrollmass
    b.line(RAND_MM, lineal_y, RAND_MM + KONTROLL_MM, lineal_y, Rgb::SCHWARZ, MASSLINIE_DICKE_MM);
    let teile = (KONTROLL_MM / KONTROLL_TEILUNG_MM).round() as usize;
    for i in 0..=teile {
        let px = RAND_MM + i as f64 * KONTROLL_TEILUNG_MM;
        let h = if i == 0 || i == teile { KONTROLL_TICK_MM } else { KONTROLL_TICK_MM / 2.0 };
        b.line(px, lineal_y - h, px, lineal_y + h, Rgb::SCHWARZ, MASSLINIE_DICKE_MM);
    }
    text(
        &mut b,
        RAND_MM,
        lineal_y + KONTROLL_TICK_MM + ZEILE_KLEIN_MM,
        &format!("Kontrollmaß: {} mm – muss im Ausdruck genau so lang sein", mm(KONTROLL_MM)),
        KLEIN_MM,
        Rgb::SCHWARZ,
        Anker::Start,
    );

    Ok(Massblatt { seite_w_mm: seite_w, seite_h_mm: seite_h, x, y, svg: b.finish() })
}

/// Haengt das Massblatt als Seite an das PDF an.
pub fn pdf_seite(doc: &mut PdfDokument, m: &Massblatt, k: &Komposition) -> Result<()> {
    doc.seite(
        m.seite_w_mm,
        m.seite_h_mm,
        None,
        &[
            SeitenElement::Zeichen { k, x: m.x, y: m.y, zuschnitt: None },
            SeitenElement::SvgSeite { svg: &m.svg },
        ],
    )
}

/// Rendert das Massblatt als PNG (weisser Grund) bei `dpi`.
pub fn png(m: &Massblatt, k: &Komposition, fonts: &Fonts, dpi: f64) -> Result<Vec<u8>> {
    let pixmap = raster::rendere_seite(
        m.seite_w_mm,
        m.seite_h_mm,
        &[SeitenKarte { k, x: m.x, y: m.y }],
        &SeitenRahmen { rechtecke: &[], rgb: [0.0, 0.0, 0.0], dicke_pt: 0.0 },
        Some(&m.svg),
        fonts,
        dpi,
    )?;
    raster::png_bytes(&pixmap, dpi)
}
