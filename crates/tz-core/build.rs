//! Ermittelt die angezeigte Programmversion (`TZDG_VERSION`, gelesen in `job.rs`).
//!
//! - Release (`APP_VERSION` gesetzt, macht der Release-Workflow): reine Versionsnummer.
//! - Sonst: Version aus Cargo.toml mit Commit-Kennung, z.B. `2.3.0+a1b2c3d`. Der Commit kommt aus
//!   `GIT_SHA` (Docker-Bau ohne `.git`) oder direkt aus Git.

use std::path::Path;
use std::process::Command;

/// Laenge der Commit-Kennung (wie die Image-Tags `sha-…`).
const COMMIT_LAENGE: usize = 7;
/// Kennung, wenn weder `GIT_SHA` noch Git verfuegbar sind (nie wie ein Release aussehen).
const COMMIT_UNBEKANNT: &str = "unbekannt";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let version = umgebung("APP_VERSION").unwrap_or_else(|| {
        let commit = umgebung("GIT_SHA")
            .or_else(git_commit)
            .map(|s| s.chars().take(COMMIT_LAENGE).collect())
            .unwrap_or_else(|| COMMIT_UNBEKANNT.to_string());
        format!("{}+{commit}", env!("CARGO_PKG_VERSION"))
    });
    println!("cargo:rustc-env=TZDG_VERSION={version}");
}

/// Umgebungsvariable; leer zaehlt als nicht gesetzt.
fn umgebung(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    std::env::var(name).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn git_commit() -> Option<String> {
    // Beide aendern sich bei Commit bzw. Zweigwechsel -> Kennung neu ermitteln
    for datei in ["HEAD", "logs/HEAD"] {
        if let Some(pfad) = git(&["rev-parse", "--git-path", datei]).filter(|p| Path::new(p).exists()) {
            println!("cargo:rerun-if-changed={pfad}");
        }
    }
    git(&["rev-parse", "HEAD"])
}

fn git(argumente: &[&str]) -> Option<String> {
    let ausgabe = Command::new("git").args(argumente).output().ok()?;
    let text = String::from_utf8(ausgabe.stdout).ok()?.trim().to_string();
    (ausgabe.status.success() && !text.is_empty()).then_some(text)
}
