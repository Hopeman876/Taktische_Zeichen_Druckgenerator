//! Downloads der Exporte und Aufraeumen des Export-Ordners.
//!
//! `GET /api/download?pfad=...` liefert eine Datei aus einem Export-Ordner oder - fuer einen
//! Ordner - ein ZIP mit seinem ganzen Inhalt (PDFs, PNGs, Sitzungsdatei, Hinweise).
//! Exporte werden nach [`AUFBEWAHRUNG`] geloescht.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Datelike, Timelike};
use serde::Deserialize;
use tokio_util::io::ReaderStream;
use zip::write::SimpleFileOptions;

use crate::befehle::im_ordner;
use crate::zustand::Geteilt;

/// So lange bleiben Exporte zum Herunterladen liegen.
pub const AUFBEWAHRUNG: Duration = Duration::from_secs(24 * 3600);
const ZIP_ENDUNG: &str = "zip";
/// Fruehestes Jahr, das ein ZIP-Zeitstempel kennt.
const ZIP_JAHR_MIN: u16 = 1980;

#[derive(Deserialize)]
pub struct DownloadArgs {
    pfad: PathBuf,
}

fn meldung(status: StatusCode, text: &str) -> Response {
    (status, Json(serde_json::json!({ "fehler": text }))).into_response()
}

/// Packt einen Ordner (rekursiv) in ein ZIP neben dem Ordner.
fn zippen(ordner: &Path) -> Result<PathBuf, String> {
    let ziel = ordner.with_extension(ZIP_ENDUNG);
    let datei = File::create(&ziel).map_err(|e| format!("{}: {e}", ziel.display()))?;
    let mut zip = zip::ZipWriter::new(datei);
    let mut optionen = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    // ZIP speichert Ortszeit ohne Zone; ohne Angabe stuende 1980 in den Eintraegen.
    let jetzt = chrono::Local::now().naive_local();
    if let Ok(zeit) = zip::DateTime::from_date_and_time(
        u16::try_from(jetzt.year()).unwrap_or(ZIP_JAHR_MIN),
        jetzt.month() as u8,
        jetzt.day() as u8,
        jetzt.hour() as u8,
        jetzt.minute() as u8,
        jetzt.second() as u8,
    ) {
        optionen = optionen.last_modified_time(zeit);
    }
    let wurzel = ordner.parent().unwrap_or(ordner);
    let mut offen = vec![ordner.to_path_buf()];
    let mut puffer = Vec::new();
    while let Some(dir) = offen.pop() {
        let mut eintraege: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        eintraege.sort();
        for pfad in eintraege {
            if pfad.is_dir() {
                offen.push(pfad);
                continue;
            }
            let name =
                pfad.strip_prefix(wurzel).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            zip.start_file(name, optionen).map_err(|e| e.to_string())?;
            puffer.clear();
            File::open(&pfad).and_then(|mut f| f.read_to_end(&mut puffer)).map_err(|e| e.to_string())?;
            zip.write_all(&puffer).map_err(|e| e.to_string())?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(ziel)
}

/// Dateiname fuer `Content-Disposition` (RFC 5987, UTF-8 prozentkodiert).
fn disposition(name: &str) -> HeaderValue {
    let kodiert: String = name
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect();
    HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{kodiert}"))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"))
}

fn inhaltstyp(pfad: &Path) -> &'static str {
    match pfad.extension().and_then(|e| e.to_str()).map(str::to_lowercase).as_deref() {
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("zip") => "application/zip",
        Some("json") => "application/json",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub async fn download(State(z): State<Geteilt>, Query(a): Query<DownloadArgs>) -> Response {
    let exporte = z.konfig.exporte();
    let pfad = match im_ordner(&exporte, &a.pfad) {
        Ok(p) if p != exporte.canonicalize().unwrap_or_default() => p,
        _ => {
            return meldung(
                StatusCode::NOT_FOUND,
                "Datei nicht gefunden (Exporte werden nach 24 Stunden gelöscht)",
            )
        }
    };
    let datei = if pfad.is_dir() {
        match tokio::task::spawn_blocking(move || zippen(&pfad)).await {
            Ok(Ok(zip)) => zip,
            Ok(Err(e)) => return meldung(StatusCode::INTERNAL_SERVER_ERROR, &e),
            Err(e) => return meldung(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    } else {
        pfad
    };
    let file = match tokio::fs::File::open(&datei).await {
        Ok(f) => f,
        Err(e) => return meldung(StatusCode::NOT_FOUND, &e.to_string()),
    };
    let name = datei.file_name().and_then(|n| n.to_str()).unwrap_or("download").to_string();
    let mut antwort = Body::from_stream(ReaderStream::new(file)).into_response();
    let h = antwort.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(inhaltstyp(&datei)));
    h.insert(header::CONTENT_DISPOSITION, disposition(&name));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    antwort
}

/// Loescht Exporte, die aelter als [`AUFBEWAHRUNG`] sind; liefert die Anzahl.
pub fn aufraeumen(exporte: &Path) -> usize {
    let Ok(eintraege) = std::fs::read_dir(exporte) else { return 0 };
    let grenze = SystemTime::now() - AUFBEWAHRUNG;
    let mut geloescht = 0;
    for e in eintraege.flatten() {
        let alt = e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < grenze);
        if !alt {
            continue;
        }
        let pfad = e.path();
        let ok = if pfad.is_dir() { std::fs::remove_dir_all(&pfad) } else { std::fs::remove_file(&pfad) };
        match ok {
            Ok(()) => geloescht += 1,
            Err(err) => log::warn!("Export {} nicht loeschbar: {err}", pfad.display()),
        }
    }
    geloescht
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordner_wird_mit_unterordnern_gezippt() {
        let dir = tempfile::tempdir().unwrap();
        let ordner = dir.path().join("abc").join("2026_Export");
        std::fs::create_dir_all(ordner.join("png")).unwrap();
        std::fs::write(ordner.join("a.pdf"), b"%PDF").unwrap();
        std::fs::write(ordner.join("png/b.png"), b"png").unwrap();
        let zip = zippen(&ordner).unwrap();
        let mut archiv = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
        let mut namen: Vec<String> =
            (0..archiv.len()).map(|i| archiv.by_index(i).unwrap().name().unwrap().to_string()).collect();
        namen.sort();
        assert_eq!(namen, ["2026_Export/a.pdf", "2026_Export/png/b.png"]);
    }

    #[test]
    fn dateiname_wird_kodiert() {
        assert_eq!(
            disposition("Übung 1.pdf").to_str().unwrap(),
            "attachment; filename*=UTF-8''%C3%9Cbung%201.pdf"
        );
    }

    #[test]
    fn neue_exporte_bleiben() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("neu")).unwrap();
        assert_eq!(aufraeumen(dir.path()), 0);
        assert!(dir.path().join("neu").exists());
    }
}
