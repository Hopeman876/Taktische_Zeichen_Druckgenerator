//! Raster-Ausgabe (PNG-Export und Vorschau) mit resvg.

use resvg::tiny_skia::{self, Pixmap, PixmapPaint, Transform};

use crate::compose::{Komposition, Platzierung};
use crate::error::{Error, Result};
use crate::fonts::Fonts;
use crate::geometry::Rect;
use crate::grafik::usvg_options;
use crate::units::{mm_to_px, CSS_PX_PER_INCH, MM_PER_INCH, PT_PER_INCH};

/// Rendert eine Komposition (Dateigroesse inkl. Beschnitt) bei `dpi`.
/// Hintergrund transparent, ausser `hintergrund` ist gesetzt.
pub fn rendere(k: &Komposition, fonts: &Fonts, dpi: f64, hintergrund: Option<[u8; 3]>) -> Result<Pixmap> {
    let w = mm_to_px(k.geometrie.datei.w, dpi).round().max(1.0) as u32;
    let h = mm_to_px(k.geometrie.datei.h, dpi).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(w, h).ok_or_else(|| Error::Png(format!("Bild {w}x{h} zu gross")))?;
    if let Some([r, g, b]) = hintergrund {
        pixmap.fill(tiny_skia::Color::from_rgba8(r, g, b, 255));
    }
    let ppm = dpi / MM_PER_INCH;

    if let Some(p) = &k.grafik {
        zeichne_grafik(&mut pixmap, p, ppm);
    }

    zeichne_svg(&mut pixmap, &k.overlay_svg, fonts, dpi)?;
    Ok(pixmap)
}

/// Zeichnet den sichtbaren Inhalt einer Grafik auf ihr Zielrechteck (mm, `ppm` = Pixel je mm).
///
/// Eigenes Teilbild = Zuschnitt auf die Inhaltsbox, damit z.B. weisse Hintergrundflaechen der
/// Vorlage den Text nicht ueberdecken.
pub fn zeichne_grafik(pixmap: &mut Pixmap, p: &Platzierung, ppm: f64) {
    let x0 = (p.ziel.x * ppm).floor();
    let y0 = (p.ziel.y * ppm).floor();
    let x1 = (p.ziel.right() * ppm).ceil();
    let y1 = (p.ziel.bottom() * ppm).ceil();
    let Some(mut teil) = Pixmap::new((x1 - x0).max(1.0) as u32, (y1 - y0).max(1.0) as u32) else { return };
    let ib = p.grafik.inhalt;
    let s = p.ziel.w * ppm / ib.w;
    let t = Transform::from_translate((p.ziel.x * ppm - x0) as f32, (p.ziel.y * ppm - y0) as f32)
        .pre_scale(s as f32, s as f32)
        .pre_translate(-ib.x as f32, -ib.y as f32);
    resvg::render(&p.grafik.tree, t, &mut teil.as_mut());
    pixmap.draw_pixmap(
        x0 as i32,
        y0 as i32,
        teil.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

/// Zeichnet ein SVG in Seitengroesse ueber die ganze Seite.
pub fn zeichne_svg(pixmap: &mut Pixmap, svg: &str, fonts: &Fonts, dpi: f64) -> Result<()> {
    let baum =
        usvg::Tree::from_str(svg, &usvg_options(fonts)).map_err(|e| Error::InternalSvg(e.to_string()))?;
    let s = (dpi / CSS_PX_PER_INCH) as f32;
    resvg::render(&baum, Transform::from_scale(s, s), &mut pixmap.as_mut());
    Ok(())
}

/// Komposition an Position (linke obere Ecke der Datei, mm) auf einer Seite.
pub struct SeitenKarte<'a> {
    pub k: &'a Komposition,
    pub x: f64,
    pub y: f64,
}

/// Rechteck-Umrisse auf einer Seite (Schnittkanten), Farbe RGB 0..1, Staerke in pt.
pub struct SeitenRahmen<'a> {
    pub rechtecke: &'a [Rect],
    pub rgb: [f32; 3],
    pub dicke_pt: f32,
}

/// Rendert eine ganze Seite (weisser Grund): Karten, Rahmen und optional ein seitengrosses
/// Hinweis-SVG. Karten ohne Beschnitt liegen deckungsgleich mit ihrem Rasterplatz.
pub fn rendere_seite(
    w_mm: f64,
    h_mm: f64,
    karten: &[SeitenKarte],
    rahmen: &SeitenRahmen,
    hinweis_svg: Option<&str>,
    fonts: &Fonts,
    dpi: f64,
) -> Result<Pixmap> {
    let w = mm_to_px(w_mm, dpi).round().max(1.0) as u32;
    let h = mm_to_px(h_mm, dpi).round().max(1.0) as u32;
    let mut seite = Pixmap::new(w, h).ok_or_else(|| Error::Png(format!("Seite {w}x{h} zu gross")))?;
    seite.fill(tiny_skia::Color::WHITE);
    let ppm = dpi / MM_PER_INCH;

    for karte in karten {
        let bild = rendere(karte.k, fonts, dpi, Some([255, 255, 255]))?;
        let (px, py) = ((karte.x * ppm).round() as i32, (karte.y * ppm).round() as i32);
        seite.draw_pixmap(px, py, bild.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }

    if let Some(svg) = hinweis_svg {
        zeichne_svg(&mut seite, svg, fonts, dpi)?;
    }

    let mut farbe = tiny_skia::Paint::default();
    let [r, g, b] = rahmen.rgb.map(|v| (v * 255.0).round() as u8);
    farbe.set_color_rgba8(r, g, b, 255);
    let strich = tiny_skia::Stroke {
        width: (rahmen.dicke_pt as f64 / PT_PER_INCH * dpi).max(1.0) as f32,
        ..Default::default()
    };
    for rect in rahmen.rechtecke {
        let flaeche = tiny_skia::Rect::from_xywh(
            (rect.x * ppm) as f32,
            (rect.y * ppm) as f32,
            (rect.w * ppm) as f32,
            (rect.h * ppm) as f32,
        );
        if let Some(flaeche) = flaeche {
            let pfad = tiny_skia::PathBuilder::from_rect(flaeche);
            seite.stroke_path(&pfad, &farbe, &strich, Transform::identity(), None);
        }
    }
    Ok(seite)
}

/// Vorschau: passt die Komposition in `max_px` ein (weisser Hintergrund).
pub fn vorschau(k: &Komposition, fonts: &Fonts, max_px: u32) -> Result<Vec<u8>> {
    let groesste = k.geometrie.datei.w.max(k.geometrie.datei.h);
    let dpi = max_px as f64 / (groesste / MM_PER_INCH);
    let pixmap = rendere(k, fonts, dpi, Some([255, 255, 255]))?;
    png_bytes(&pixmap, dpi)
}

/// Kodiert als PNG mit DPI-Angabe (pHYs), damit Druckprogramme die Groesse kennen.
pub fn png_bytes(pixmap: &Pixmap, dpi: f64) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, pixmap.width(), pixmap.height());
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let ppm = (dpi / 0.0254).round() as u32;
        enc.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
        let mut writer = enc.write_header().map_err(|e| Error::Png(e.to_string()))?;
        // tiny-skia speichert vormultipliziert -> fuer PNG demultiplizieren
        let mut data = Vec::with_capacity(pixmap.data().len());
        for p in pixmap.pixels() {
            let c = p.demultiply();
            data.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
        writer.write_image_data(&data).map_err(|e| Error::Png(e.to_string()))?;
    }
    Ok(out)
}

/// Vorschaubild einer Vorlage (nur sichtbarer Inhalt, eingepasst in `max_px`).
pub fn miniatur(g: &crate::grafik::Grafik, max_px: u32) -> Result<Vec<u8>> {
    let ib = g.inhalt;
    let s = max_px as f64 / ib.w.max(ib.h);
    let w = (ib.w * s).round().max(1.0) as u32;
    let h = (ib.h * s).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(w, h).ok_or_else(|| Error::Png("Miniatur zu gross".into()))?;
    let t = Transform::from_scale(s as f32, s as f32).pre_translate(-ib.x as f32, -ib.y as f32);
    resvg::render(&g.tree, t, &mut pixmap.as_mut());
    png_bytes(&pixmap, 96.0)
}
