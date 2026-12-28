//! Bilder zu den Zeichen, z. B. das Foto des echten Fahrzeugs. Im Online-Memory zeigt die zweite
//! Karte eines Paares dann das Bild statt des Namens.
//!
//! Die Zuordnung gilt **dauerhaft** und fuer alle Spielsitzungen: Sie haengt an der Vorlage (Pfad
//! relativ zum Vorlagenordner) und liegt in der Datenbank, ist also in der Datensicherung enthalten.
//! Jedes Bild wird neu als JPEG gespeichert. Das entfernt Metadaten wie den Aufnahmeort.

use std::io::Cursor;
use std::path::PathBuf;

use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbImage};
use serde::{Deserialize, Serialize};

use crate::basis::Geteilt;
use crate::befehle::{vorlage_absolut, vorlage_relativ};
use crate::bingo::{fehler, intern, ok, Ergebnis};
use crate::db_memory::MemoryDb;

/// Laengste Kante des aufbewahrten Bildes. Reicht bei 300 DPI fuer rund 100 mm Kartenbreite.
const GROSS_PX: u32 = 1200;
/// Laengste Kante im Spiel (wird an jedes Handy uebertragen).
const KLEIN_PX: u32 = 512;
const QUALITAET: u8 = 85;
/// Groesstes angenommenes Bild; die Oberflaeche verkleinert vorher.
const MAX_BYTES: usize = 10 * 1024 * 1024;
/// Groesste Kantenlaenge und Speicherbedarf beim Dekodieren (gegen praeparierte Bilder).
const MAX_KANTE_PX: u32 = 12_000;
const MAX_SPEICHER: u64 = 256 * 1024 * 1024;
const WEISS: u8 = 255;

/// JPEG als Data-URL fuer die Oberflaeche.
pub(crate) fn jpeg_url(jpeg: &[u8]) -> String {
    format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(jpeg))
}

/// Durchsichtige Stellen (PNG) auf Weiss legen, JPEG kennt keine Transparenz.
fn auf_weiss(bild: &DynamicImage) -> RgbImage {
    let rgba = bild.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let misch = |k: u8| {
            let (k, a) = (u32::from(k), u32::from(a));
            u8::try_from((k * a + u32::from(WEISS) * (u32::from(WEISS) - a)) / u32::from(WEISS))
                .unwrap_or(WEISS)
        };
        image::Rgb([misch(r), misch(g), misch(b)])
    })
}

/// Verkleinert auf hoechstens `max` Pixel Kantenlaenge (nie vergroessern) und kodiert als JPEG.
fn als_jpeg(bild: &DynamicImage, max: u32) -> Result<Vec<u8>, String> {
    let passend = if bild.width().max(bild.height()) > max {
        bild.resize(max, max, FilterType::Lanczos3)
    } else {
        bild.clone()
    };
    let mut aus = Vec::new();
    JpegEncoder::new_with_quality(&mut aus, QUALITAET)
        .encode_image(&auf_weiss(&passend))
        .map_err(|e| e.to_string())?;
    Ok(aus)
}

/// Prueft und verkleinert ein hochgeladenes Bild (PNG oder JPEG); liefert (gross, klein).
fn aufbereiten(daten: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let lesbar = |_| "Das Bild ist nicht lesbar. Möglich sind JPG und PNG.".to_string();
    let mut leser = ImageReader::new(Cursor::new(daten)).with_guessed_format().map_err(|e| e.to_string())?;
    let mut grenzen = Limits::default();
    grenzen.max_image_width = Some(MAX_KANTE_PX);
    grenzen.max_image_height = Some(MAX_KANTE_PX);
    grenzen.max_alloc = Some(MAX_SPEICHER);
    leser.limits(grenzen);
    let mut decoder = leser.into_decoder().map_err(lesbar)?;
    // Handyfotos liegen oft gedreht in der Datei und merken sich nur die Drehung
    let lage = decoder.orientation().map_err(lesbar)?;
    let mut bild = DynamicImage::from_decoder(decoder).map_err(lesbar)?;
    bild.apply_orientation(lage);
    Ok((als_jpeg(&bild, GROSS_PX)?, als_jpeg(&bild, KLEIN_PX)?))
}

#[derive(Serialize)]
struct Zeile {
    /// Schluessel: Pfad relativ zum Vorlagenordner.
    vorlage: String,
    /// Pfad wie im Katalog; `None`, wenn es die Vorlage nicht mehr gibt.
    pfad: Option<PathBuf>,
    /// Unix-Millisekunden, zugleich Kennung der Fassung fuer den Browser-Cache.
    geaendert: i64,
}

/// `GET /api/memory/bilder`: alle Zuordnungen (ohne Bildinhalt).
async fn alle(State(z): State<Geteilt>) -> Ergebnis<Response> {
    let ordner = &z.konfig.vorlagen;
    let liste: Vec<Zeile> =
        z.db.paarbilder()
            .map_err(intern)?
            .into_iter()
            .map(|b| Zeile {
                pfad: vorlage_absolut(ordner, &b.vorlage).map(|_| ordner.join(&b.vorlage)),
                vorlage: b.vorlage,
                geaendert: b.geaendert,
            })
            .collect();
    Ok(Json(liste).into_response())
}

#[derive(Deserialize)]
struct Neu {
    /// Vorlage, wie sie im Katalog steht.
    pfad: PathBuf,
    /// Bild als Base64 (ohne Data-URL-Kopf).
    bild: String,
}

/// `POST /api/memory/bilder`: Bild zu einer Vorlage hinterlegen oder ersetzen.
async fn hinterlegen(State(z): State<Geteilt>, Json(n): Json<Neu>) -> Ergebnis<Response> {
    let schlecht = |e: String| fehler(StatusCode::BAD_REQUEST, e);
    let vorlage = vorlage_relativ(&z.konfig.vorlagen, &n.pfad).map_err(schlecht)?;
    let daten = base64::engine::general_purpose::STANDARD
        .decode(n.bild.as_bytes())
        .map_err(|_| schlecht("Das Bild wurde nicht vollständig übertragen.".into()))?;
    if daten.len() > MAX_BYTES {
        return Err(schlecht(format!("Das Bild ist größer als {} MB.", MAX_BYTES / 1024 / 1024)));
    }
    let (gross, klein) = tokio::task::spawn_blocking(move || aufbereiten(&daten))
        .await
        .map_err(|e| intern(e.to_string()))?
        .map_err(schlecht)?;
    let geaendert = chrono::Utc::now().timestamp_millis();
    z.db.paarbild_speichern(&vorlage, &gross, &klein, geaendert).map_err(intern)?;
    let pfad = Some(z.konfig.vorlagen.join(&vorlage));
    Ok(Json(Zeile { vorlage, pfad, geaendert }).into_response())
}

#[derive(Deserialize)]
struct Wahl {
    vorlage: String,
}

#[derive(Deserialize)]
struct BildWahl {
    vorlage: String,
    #[serde(default)]
    gross: bool,
}

/// `GET /api/memory/bilder/bild?vorlage=…&v=…`: ein Bild in Spielgroesse, mit `gross=true` in der
/// aufbewahrten Groesse. `v` wechselt mit jeder Fassung, deshalb darf der Browser es behalten.
async fn bild(State(z): State<Geteilt>, Query(w): Query<BildWahl>) -> Ergebnis<Response> {
    let jpeg = if w.gross { z.db.paarbild_gross(&w.vorlage) } else { z.db.paarbild(&w.vorlage) }
        .map_err(intern)?
        .ok_or_else(|| fehler(StatusCode::NOT_FOUND, "Zu diesem Zeichen ist kein Bild hinterlegt."))?;
    let kopf = [(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "private, max-age=86400")];
    Ok((kopf, jpeg).into_response())
}

/// `POST /api/memory/bilder/entfernen`: Zuordnung loeschen; danach steht wieder der Name da.
async fn entfernen(State(z): State<Geteilt>, Json(w): Json<Wahl>) -> Ergebnis<Response> {
    if z.db.paarbild_entfernen(&w.vorlage).map_err(intern)? {
        Ok(ok())
    } else {
        Err(fehler(StatusCode::NOT_FOUND, "Zu diesem Zeichen ist kein Bild hinterlegt."))
    }
}

/// Routen der hinterlegten Bilder, alle nur mit Zugangscode.
pub fn routen(z: Geteilt) -> Router {
    Router::new()
        .route("/api/memory/bilder", get(alle).post(hinterlegen))
        .route("/api/memory/bilder/bild", get(bild))
        .route("/api/memory/bilder/entfernen", post(entfernen))
        .with_state(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(breite: u32, hoehe: u32, pixel: [u8; 4]) -> Vec<u8> {
        let mut aus = Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(breite, hoehe, image::Rgba(pixel))
            .write_to(&mut aus, image::ImageFormat::Png)
            .unwrap();
        aus.into_inner()
    }

    #[test]
    fn verkleinert_und_legt_auf_weiss() {
        let (gross, klein) = aufbereiten(&png(2400, 600, [255, 0, 0, 0])).unwrap();
        let g = image::load_from_memory(&gross).unwrap();
        let k = image::load_from_memory(&klein).unwrap().to_rgb8();
        assert_eq!((g.width(), g.height()), (1200, 300));
        assert_eq!((k.width(), k.height()), (512, 128));
        assert!(k.get_pixel(5, 5).0.iter().all(|&v| v > 250), "durchsichtig wird weiss");
        let (gross, _) = aufbereiten(&png(40, 30, [0, 0, 255, 255])).unwrap();
        assert_eq!(image::load_from_memory(&gross).unwrap().width(), 40, "nie vergroessern");
    }

    #[test]
    fn lehnt_anderes_ab() {
        assert!(aufbereiten(b"<svg/>").is_err());
        assert!(aufbereiten(&png(MAX_KANTE_PX + 1, 1, [0; 4])).is_err());
    }
}
