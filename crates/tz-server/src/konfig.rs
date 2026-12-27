//! Einstellungen des Servers aus Umgebungsvariablen (im Container ueber Docker Compose gesetzt).

use std::path::PathBuf;

/// Interner Port im Container (nach aussen: `HOST_PORT` in Compose).
pub const STANDARD_PORT: u16 = 8080;
const STANDARD_DATEN: &str = "/app/data";
const STANDARD_VORLAGEN: &str = "/app/vorlagen";
const STANDARD_SCHRIFTEN: &str = "/app/schriften";
const STANDARD_STATIC: &str = "/app/static";
const STANDARD_SITZUNG_STUNDEN: u64 = 48;
/// Abstand der Sicherungslaeufe in Stunden (geschrieben wird nur bei Aenderungen).
const STANDARD_SICHERUNG_STUNDEN: u64 = 1;
/// Kuerzester erlaubter Zugangscode (Zeichen).
pub const ZUGANG_CODE_MIN: usize = 8;

/// Server-Konfiguration.
#[derive(Debug, Clone)]
pub struct Konfig {
    pub port: u16,
    pub daten: PathBuf,
    pub vorlagen: PathBuf,
    pub schriften: PathBuf,
    pub statisch: PathBuf,
    pub app_name: String,
    pub zugang_code: String,
    pub sitzung_stunden: u64,
    /// Cookie nur ueber HTTPS senden (nur fuer Tests im LAN abschalten).
    pub cookie_secure: bool,
    /// Client-Adresse aus `X-Forwarded-For` lesen (nur hinter dem eigenen Reverse-Proxy).
    pub proxy_vertrauen: bool,
    /// Oeffentliche Adresse (z. B. `https://bingo.example.org`) fuer Links und QR-Codes.
    /// Ohne Angabe gilt die Adresse, unter der die Seite gerade aufgerufen wurde.
    pub app_url: Option<String>,
    /// Online-Bingo anbieten (`ONLINE_BINGO`, Standard an). Der Spiele-Server bietet es immer an.
    pub online_bingo: bool,
    /// Online-Schiffe-versenken anbieten (`ONLINE_SCHIFFE`, Standard an). Der Spiele-Server bietet
    /// es immer an.
    pub online_schiffe: bool,
    /// Online-Memory anbieten (`ONLINE_MEMORY`, Standard an). Der Spiele-Server bietet es immer an.
    pub online_memory: bool,
    /// Abstand der Datenbank-Sicherungen in Stunden (`SICHERUNG_STUNDEN`, 0 = aus).
    pub sicherung_stunden: u64,
}

fn text(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn pfad(name: &str, standard: &str) -> PathBuf {
    PathBuf::from(text(name).unwrap_or_else(|| standard.to_string()))
}

fn schalter(name: &str, standard: bool) -> Result<bool, String> {
    match text(name).map(|v| v.to_lowercase()) {
        None => Ok(standard),
        Some(v) if ["1", "true", "ja", "yes", "on"].contains(&v.as_str()) => Ok(true),
        Some(v) if ["0", "false", "nein", "no", "off"].contains(&v.as_str()) => Ok(false),
        Some(v) => Err(format!("{name}: \"{v}\" ist kein Ja/Nein-Wert (true/false)")),
    }
}

fn zahl<T: std::str::FromStr>(name: &str, standard: T) -> Result<T, String> {
    match text(name) {
        None => Ok(standard),
        Some(v) => v.parse().map_err(|_| format!("{name}: \"{v}\" ist keine gueltige Zahl")),
    }
}

/// `APP_URL`: muss mit http:// oder https:// beginnen; ein abschliessender `/` wird entfernt.
fn app_url() -> Result<Option<String>, String> {
    match text("APP_URL") {
        None => Ok(None),
        Some(u) if u.starts_with("https://") || u.starts_with("http://") => {
            Ok(Some(u.trim_end_matches('/').to_string()))
        }
        Some(u) => Err(format!("APP_URL: \"{u}\" muss mit https:// (oder http://) beginnen")),
    }
}

/// Zugangscode aus `ZUGANG_CODE_FILE` (Docker-Secret) oder `ZUGANG_CODE`.
fn zugang_code() -> Result<String, String> {
    let code = match text("ZUGANG_CODE_FILE") {
        Some(datei) => std::fs::read_to_string(&datei)
            .map_err(|e| format!("ZUGANG_CODE_FILE {datei} nicht lesbar: {e}"))?
            .trim()
            .to_string(),
        None => text("ZUGANG_CODE").ok_or("ZUGANG_CODE (oder ZUGANG_CODE_FILE) muss gesetzt sein")?,
    };
    if code.chars().count() < ZUGANG_CODE_MIN {
        return Err(format!("Der Zugangscode muss mindestens {ZUGANG_CODE_MIN} Zeichen lang sein"));
    }
    Ok(code)
}

impl Konfig {
    /// Liest die Umgebung. Der Zugangscode ist Pflicht (die App ist aus dem Internet erreichbar).
    /// `standard_name`: Anzeigename, wenn `APP_NAME` fehlt.
    pub fn aus_umgebung(standard_name: &str) -> Result<Self, String> {
        Ok(Self {
            port: zahl("PORT", STANDARD_PORT)?,
            daten: pfad("DATA_DIR", STANDARD_DATEN),
            vorlagen: pfad("VORLAGEN_DIR", STANDARD_VORLAGEN),
            schriften: pfad("SCHRIFTEN_DIR", STANDARD_SCHRIFTEN),
            statisch: pfad("STATIC_DIR", STANDARD_STATIC),
            app_name: text("APP_NAME").unwrap_or_else(|| standard_name.to_string()),
            zugang_code: zugang_code()?,
            sitzung_stunden: zahl("SESSION_MAX_AGE_HOURS", STANDARD_SITZUNG_STUNDEN)?.max(1),
            cookie_secure: schalter("COOKIE_SECURE", true)?,
            proxy_vertrauen: schalter("PROXY_VERTRAUEN", false)?,
            app_url: app_url()?,
            online_bingo: schalter("ONLINE_BINGO", true)?,
            online_schiffe: schalter("ONLINE_SCHIFFE", true)?,
            online_memory: schalter("ONLINE_MEMORY", true)?,
            sicherung_stunden: zahl("SICHERUNG_STUNDEN", STANDARD_SICHERUNG_STUNDEN)?,
        })
    }

    /// Nur der Port (fuer die Pruefung `health`, ohne Zugangscode).
    pub fn port() -> u16 {
        zahl("PORT", STANDARD_PORT).unwrap_or(STANDARD_PORT)
    }

    /// Nur der Datenordner (fuer den Befehl `sicherung`, ohne Zugangscode).
    pub fn daten_ordner() -> PathBuf {
        pfad("DATA_DIR", STANDARD_DATEN)
    }

    /// Ordner der Exporte (werden nach dem Download bzw. nach einer Frist geloescht).
    pub fn exporte(&self) -> PathBuf {
        self.daten.join("exporte")
    }

    /// Ordner der dauerhaft gespeicherten Projektdateien (`*.tzdg.json`).
    pub fn projekte(&self) -> PathBuf {
        self.daten.join("projekte")
    }

    /// Ordner der dauerhaft gespeicherten Uebersichten (`*.tzdg-uebersicht.json`).
    pub fn uebersichten(&self) -> PathBuf {
        self.daten.join("uebersichten")
    }

    /// Datenbankdatei im Datenordner (jeder Server hat seine eigene).
    pub fn datenbank(&self, datei: &str) -> PathBuf {
        self.daten.join(datei)
    }
}

/// Version (dieselbe wie in der Oberflaeche) und Bauzeit (im Image als Umgebungsvariable gesetzt).
pub fn version_text() -> String {
    let bau = text("BUILD_DATE").unwrap_or_else(|| "unbekannt".into());
    format!("{} (Build: {bau})", tz_core::job::VERSION)
}
