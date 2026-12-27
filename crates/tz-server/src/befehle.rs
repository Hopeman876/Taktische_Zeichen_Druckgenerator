//! Die Befehle der Oberflaeche als `POST /api/befehl/{name}` (JSON rein, JSON raus).
//! Jeder Server legt fest, welche davon er anbietet (`server::router`).
//!
//! Namen und Argumente entsprechen den Tauri-Kommandos der Desktop-App (Argumente in
//! camelCase wie bei Tauri), damit `api.ts` nur den Transport umschaltet. Unterschiede zur
//! Desktop-App:
//! - Vorlagen kommen nur aus `VORLAGEN_DIR`; jeder Dateipfad einer Anfrage muss darin liegen.
//! - Exporte landen in einem zufaellig benannten Ordner unter `DATA_DIR/exporte`; die
//!   Oberflaeche laedt sie ueber `/api/download` herunter.
//! - Dateien oeffnen oder Ordner im Explorer zeigen gibt es nicht.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::extract::{Path as UrlPfad, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

use tz_befehle::{
    fehler, AppEinstellungen, BefehlErgebnis, Ordner, Plattform, UebersichtTeil, EINSTELLUNGEN_DATEI,
};
use tz_core::beispiele::BEISPIEL_ORDNER;
use tz_core::compose::ZeichenSpec;
use tz_core::config::DruckConfig;
use tz_core::export::bogen::BogenLayout;
use tz_core::job::{self, ExportAuftrag, Fortschritt};
use tz_core::katalog::{self, VorlageRef};
use tz_core::spiel::{self, SpielAuftrag, SpielZeichen, Spielart};

use tz_core::uebersicht::{self, Uebersicht, UebersichtAuftrag, Vorlagensuche};

use crate::basis::Geteilt;
use crate::zugang::neues_token;
use crate::{projekte, uebersichten};

/// Laenge des Zufallsnamens eines Export-Ordners (Hex-Zeichen).
const EXPORT_ID_LAENGE: usize = 16;
/// Endung der Dateien, die `json_speichern` anlegen darf.
const JSON_ENDUNG: &str = ".json";
const NUR_DESKTOP: &str = "Im Browser nicht verfügbar";

/// Fortschritt eines Exports an alle offenen Ereignis-Verbindungen.
struct SseFortschritt {
    sender: broadcast::Sender<String>,
    abbruch: Arc<AtomicBool>,
}

#[derive(Serialize)]
struct FortschrittEvent<'a> {
    fertig: usize,
    gesamt: usize,
    schritt: &'a str,
}

impl Fortschritt for SseFortschritt {
    fn melde(&self, fertig: usize, gesamt: usize, schritt: &str) {
        if let Ok(json) = serde_json::to_string(&FortschrittEvent { fertig, gesamt, schritt }) {
            // Ohne Empfaenger (niemand schaut zu) ist das kein Fehler
            let _ = self.sender.send(json);
        }
    }

    fn abgebrochen(&self) -> bool {
        self.abbruch.load(Ordering::Relaxed)
    }
}

/// Liegt `pfad` (aufgeloest, ohne `..` und Links) in `basis`? Liefert den aufgeloesten Pfad.
pub fn im_ordner(basis: &Path, pfad: &Path) -> BefehlErgebnis<PathBuf> {
    let basis = basis.canonicalize().map_err(|e| format!("{}: {e}", basis.display()))?;
    let pfad = pfad.canonicalize().map_err(|_| format!("Datei nicht gefunden: {}", pfad.display()))?;
    if pfad.starts_with(&basis) {
        Ok(pfad)
    } else {
        Err(format!("Zugriff verweigert: {}", pfad.display()))
    }
}

/// Absoluten Vorlagenpfad in einen relativen (mit `/` getrennt) umwandeln, nur innerhalb des
/// Vorlagenordners. So bleiben gespeicherte Verweise gueltig, wenn der Ordner umzieht.
pub fn vorlage_relativ(vorlagen: &Path, pfad: &Path) -> BefehlErgebnis<String> {
    let echt = im_ordner(vorlagen, pfad)?;
    let basis = vorlagen.canonicalize().map_err(|e| e.to_string())?;
    let rel = echt.strip_prefix(&basis).map_err(|e| e.to_string())?;
    Ok(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// Relativen Pfad wieder aufloesen; `None`, wenn er nicht (mehr) im Vorlagenordner liegt.
pub fn vorlage_absolut(vorlagen: &Path, rel: &str) -> Option<PathBuf> {
    let teil = Path::new(rel);
    if teil.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    im_ordner(vorlagen, &vorlagen.join(teil)).ok()
}

/// Pfad einer Vorlage: im Vorlagenordner oder bei den Beispielzeichen der Tour
/// (`DATA_DIR/beispiele`). Liefert den aufgeloesten Pfad.
fn vorlagen_pfad(z: &Geteilt, pfad: &Path) -> BefehlErgebnis<PathBuf> {
    im_ordner(&z.konfig.vorlagen, pfad)
        .or_else(|e| im_ordner(&z.konfig.daten.join(BEISPIEL_ORDNER), pfad).map_err(|_| e))
}

/// Suche nach den Grafiken einer Uebersicht: nur im Vorlagenordner und bei den Beispielzeichen.
pub fn vorlagensuche(z: &Geteilt) -> Vorlagensuche {
    Vorlagensuche {
        ordner: z.konfig.vorlagen.clone(),
        weitere: vec![z.konfig.daten.join(BEISPIEL_ORDNER)],
        nur_in_ordnern: true,
    }
}

fn pruefe_vorlage(z: &Geteilt, v: &VorlageRef) -> BefehlErgebnis<()> {
    match v {
        VorlageRef::Datei { pfad } => vorlagen_pfad(z, pfad).map(|_| ()),
        VorlageRef::Blanko { .. } => Ok(()),
    }
}

fn pruefe_alle<'a>(z: &Geteilt, vorlagen: impl IntoIterator<Item = &'a VorlageRef>) -> BefehlErgebnis<()> {
    vorlagen.into_iter().try_for_each(|v| pruefe_vorlage(z, v))
}

/// Neuer, zufaellig benannter Ordner fuer einen Export.
pub fn export_ziel(z: &Geteilt) -> BefehlErgebnis<PathBuf> {
    let mut id = neues_token()?;
    id.truncate(EXPORT_ID_LAENGE);
    let ordner = z.konfig.exporte().join(id);
    std::fs::create_dir_all(&ordner).map_err(fehler)?;
    Ok(ordner)
}

fn args<T: DeserializeOwned>(wert: Value) -> BefehlErgebnis<T> {
    serde_json::from_value(wert).map_err(|e| format!("Ungültige Anfrage: {e}"))
}

fn json<T: Serialize>(wert: T) -> BefehlErgebnis<Value> {
    serde_json::to_value(wert).map_err(fehler)
}

/// Rechenintensives im Hintergrund-Thread.
async fn blocking(f: impl FnOnce() -> BefehlErgebnis<Value> + Send + 'static) -> BefehlErgebnis<Value> {
    tokio::task::spawn_blocking(f).await.map_err(fehler)?
}

fn einstellungen_pfad(z: &Geteilt) -> PathBuf {
    z.konfig.daten.join(EINSTELLUNGEN_DATEI)
}

#[derive(Deserialize)]
struct MitConfig {
    config: DruckConfig,
}

#[derive(Deserialize)]
struct EinstellungenArgs {
    einstellungen: AppEinstellungen,
}

#[derive(Deserialize)]
struct SpielRasterArgs {
    art: Spielart,
    config: DruckConfig,
    anzahl: usize,
}

#[derive(Deserialize)]
struct SpielVorschauArgs {
    art: Spielart,
    zeichen: Vec<SpielZeichen>,
    config: DruckConfig,
    seite: usize,
    dpi: f64,
}

#[derive(Deserialize)]
struct MassblattArgs {
    zeichen: ZeichenSpec,
    config: DruckConfig,
    dpi: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VorschauArgs {
    zeichen: ZeichenSpec,
    config: DruckConfig,
    schnittlinien: bool,
    max_px: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MiniaturArgs {
    pfad: PathBuf,
    max_px: u32,
}

#[derive(Deserialize)]
struct AuftragArgs<T> {
    auftrag: T,
}

#[derive(Deserialize)]
struct PruefenArgs {
    zeichen: Vec<ZeichenSpec>,
    config: DruckConfig,
}

#[derive(Deserialize)]
struct VorlagenArgs {
    vorlagen: Vec<VorlageRef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SchriftArgs {
    hoehe_mm: f64,
}

#[derive(Deserialize)]
struct PfadArgs {
    pfad: PathBuf,
}

#[derive(Deserialize)]
struct JsonSpeichernArgs {
    pfad: PathBuf,
    daten: Value,
}

#[derive(Deserialize)]
struct UebersichtArgs {
    uebersicht: Uebersicht,
}

#[derive(Deserialize)]
struct UebersichtVorschauArgs {
    uebersicht: Uebersicht,
    teil: UebersichtTeil,
    seite: usize,
    dpi: f64,
}

#[derive(Deserialize)]
struct DateiArgs {
    datei: String,
}

#[derive(Deserialize)]
struct AblegenArgs {
    name: String,
    session: Value,
    #[serde(default)]
    ueberschreiben: bool,
}

/// Fuehrt einen Befehl aus.
pub async fn ausfuehren(z: Geteilt, name: &str, a: Value) -> BefehlErgebnis<Value> {
    match name {
        "app_info" => {
            let mut info = tz_befehle::app_info(
                Plattform::Web,
                Ordner {
                    vorlagen: z.konfig.vorlagen.clone(),
                    ausgabe: z.konfig.exporte(),
                    daten: z.konfig.daten.clone(),
                },
            );
            info.online_bingo = z.konfig.online_bingo;
            info.online_schiffe = z.konfig.online_schiffe;
            info.online_memory = z.konfig.online_memory;
            json(info)
        }
        "einstellungen_laden" => {
            let mut e = tz_befehle::einstellungen_laden(&einstellungen_pfad(&z));
            // Ordner bestimmt der Server, nicht die gespeicherten Einstellungen
            e.vorlagen_ordner = None;
            e.ausgabe_ordner = None;
            json(e)
        }
        "einstellungen_speichern" => {
            let mut e = args::<EinstellungenArgs>(a)?.einstellungen;
            e.vorlagen_ordner = None;
            e.ausgabe_ordner = None;
            tz_befehle::einstellungen_speichern(&einstellungen_pfad(&z), &e)?;
            Ok(Value::Null)
        }
        "config_pruefen" => json(args::<MitConfig>(a)?.config.pruefe()),
        "bogen_layout" => json(BogenLayout::berechne(&args::<MitConfig>(a)?.config).map_err(fehler)?),
        "spiel_raster" => {
            let a: SpielRasterArgs = args(a)?;
            json(tz_befehle::spiel_raster(a.art, &a.config, a.anzahl)?)
        }
        "spiel_vorschau" => {
            let a: SpielVorschauArgs = args(a)?;
            pruefe_alle(&z, a.zeichen.iter().map(|s| &s.vorlage))?;
            blocking(move || {
                let (fonts, cache) = (z.fonts(), z.cache.clone());
                json(tz_befehle::spiel_vorschau(
                    a.art, &a.zeichen, &a.config, a.seite, a.dpi, &fonts, &cache,
                )?)
            })
            .await
        }
        "massblatt_vorschau" => {
            let a: MassblattArgs = args(a)?;
            pruefe_vorlage(&z, &a.zeichen.vorlage)?;
            blocking(move || {
                json(tz_befehle::massblatt_vorschau(&a.zeichen, &a.config, a.dpi, &z.fonts(), &z.cache)?)
            })
            .await
        }
        "spiel_exportieren" => {
            let mut a = args::<AuftragArgs<SpielAuftrag>>(a)?.auftrag;
            pruefe_alle(&z, a.zeichen.iter().map(|s| &s.vorlage))?;
            a.ziel_ordner = export_ziel(&z)?;
            blocking(move || {
                let f = fortschritt(&z);
                json(spiel::exportiere_spiel(&a, &z.fonts(), &z.cache, &f).map_err(fehler)?)
            })
            .await
        }
        "uebersicht_pruefen" => {
            let u = args::<UebersichtArgs>(a)?.uebersicht;
            blocking(move || json(tz_befehle::uebersicht_pruefen(&u, &vorlagensuche(&z)))).await
        }
        "uebersicht_vorschau" => {
            let a: UebersichtVorschauArgs = args(a)?;
            blocking(move || {
                let (suche, fonts) = (vorlagensuche(&z), z.fonts());
                json(tz_befehle::uebersicht_vorschau(
                    &a.uebersicht,
                    &suche,
                    a.teil,
                    a.seite,
                    a.dpi,
                    &fonts,
                    &z.cache,
                )?)
            })
            .await
        }
        "uebersicht_exportieren" => {
            let mut a = args::<AuftragArgs<UebersichtAuftrag>>(a)?.auftrag;
            a.ziel_ordner = export_ziel(&z)?;
            blocking(move || {
                let f = fortschritt(&z);
                json(
                    uebersicht::exportiere(&a, &vorlagensuche(&z), &z.fonts(), &z.cache, &f)
                        .map_err(fehler)?,
                )
            })
            .await
        }
        "projekte_liste" => {
            blocking(move || json(projekte::liste(&z.konfig.projekte(), &vorlagensuche(&z))?)).await
        }
        "projekt_laden" => {
            let a: DateiArgs = args(a)?;
            blocking(move || projekte::laden(&z.konfig.projekte(), &a.datei)).await
        }
        "projekt_speichern" => {
            let a: AblegenArgs = args(a)?;
            blocking(move || {
                json(projekte::speichern(&z.konfig.projekte(), &a.name, &a.session, a.ueberschreiben)?)
            })
            .await
        }
        "uebersichten_liste" => blocking(move || json(uebersichten::liste(&z.konfig.uebersichten())?)).await,
        "uebersicht_laden" => {
            let a: DateiArgs = args(a)?;
            blocking(move || uebersichten::laden(&z.konfig.uebersichten(), &a.datei)).await
        }
        "uebersicht_speichern" => {
            let a: AblegenArgs = args(a)?;
            blocking(move || {
                let ordner = z.konfig.uebersichten();
                json(uebersichten::speichern(&ordner, &a.name, &a.session, a.ueberschreiben)?)
            })
            .await
        }
        "beispiel_zeichen" => {
            blocking(move || json(tz_befehle::beispiel_zeichen(&z.konfig.daten.join(BEISPIEL_ORDNER))?)).await
        }
        "katalog_laden" => blocking(move || json(katalog::scan(&z.konfig.vorlagen).map_err(fehler)?)).await,
        "schriften" => blocking(move || json(z.fonts().familien())).await,
        "schriften_bericht" => {
            blocking(move || json(tz_befehle::schriften_bericht(&z.konfig.vorlagen, &z.fonts())?)).await
        }
        "vorschau" => {
            let a: VorschauArgs = args(a)?;
            pruefe_vorlage(&z, &a.zeichen.vorlage)?;
            blocking(move || {
                let (fonts, cache) = (z.fonts(), z.cache.clone());
                json(tz_befehle::vorschau(&a.zeichen, &a.config, a.schnittlinien, a.max_px, &fonts, &cache)?)
            })
            .await
        }
        "miniatur" => {
            let a: MiniaturArgs = args(a)?;
            let pfad = vorlagen_pfad(&z, &a.pfad)?;
            let _frei = z.miniaturen.acquire().await.map_err(fehler)?;
            let z = z.clone();
            blocking(move || json(tz_befehle::miniatur(&pfad, a.max_px, &z.fonts(), &z.cache)?)).await
        }
        "exportieren" => {
            let mut a = args::<AuftragArgs<ExportAuftrag>>(a)?.auftrag;
            pruefe_alle(&z, a.posten.iter().map(|p| &p.zeichen.vorlage))?;
            a.ziel_ordner = export_ziel(&z)?;
            blocking(move || {
                let f = fortschritt(&z);
                json(job::exportiere(&a, &z.fonts(), &z.cache, &f).map_err(fehler)?)
            })
            .await
        }
        "auftrag_pruefen" => {
            let a: PruefenArgs = args(a)?;
            pruefe_alle(&z, a.zeichen.iter().map(|s| &s.vorlage))?;
            blocking(move || json(job::pruefe_auftrag(&a.zeichen, &a.config, &z.fonts(), &z.cache))).await
        }
        "schriften_pruefen" => {
            let a: VorlagenArgs = args(a)?;
            pruefe_alle(&z, &a.vorlagen)?;
            blocking(move || json(job::pruefe_schriften(&a.vorlagen, &z.fonts(), &z.cache))).await
        }
        "export_abbrechen" => {
            z.abbruch.store(true, Ordering::Relaxed);
            Ok(Value::Null)
        }
        "cache_leeren" => {
            z.cache.leeren();
            Ok(Value::Null)
        }
        "schrift_empfehlung" => {
            json(tz_core::config::empfohlene_schrift_pt(args::<SchriftArgs>(a)?.hoehe_mm))
        }
        "json_speichern" => {
            let a: JsonSpeichernArgs = args(a)?;
            json_speichern(&z, &a.pfad, &a.daten)?;
            Ok(Value::Null)
        }
        "ordner_existiert" => {
            let pfad = args::<PfadArgs>(a)?.pfad;
            json(pfad == z.konfig.vorlagen && pfad.is_dir())
        }
        "pfad_oeffnen" | "ordner_oeffnen" | "json_laden" | "schriften_exportieren" => Err(NUR_DESKTOP.into()),
        _ => Err(format!("Unbekannter Befehl: {name}")),
    }
}

fn fortschritt(z: &Geteilt) -> SseFortschritt {
    z.abbruch.store(false, Ordering::Relaxed);
    SseFortschritt { sender: z.fortschritt.clone(), abbruch: z.abbruch.clone() }
}

/// Sitzungsdatei eines Exports ablegen: nur als `.json` in einem vorhandenen Export-Ordner.
fn json_speichern(z: &Geteilt, pfad: &Path, daten: &Value) -> BefehlErgebnis<()> {
    let name = pfad.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if !name.ends_with(JSON_ENDUNG) {
        return Err(format!("Nur {JSON_ENDUNG}-Dateien erlaubt"));
    }
    let ordner = im_ordner(&z.konfig.exporte(), pfad.parent().unwrap_or(Path::new("")))?;
    let text = serde_json::to_string_pretty(daten).map_err(fehler)?;
    std::fs::write(ordner.join(name), text).map_err(fehler)
}

/// HTTP-Handler: `POST /api/befehl/{name}`. `erlaubt`: nur diese Befehle (`None` = alle).
pub async fn handler(
    State(z): State<Geteilt>,
    UrlPfad(name): UrlPfad<String>,
    Json(a): Json<Value>,
    erlaubt: Option<&[&str]>,
) -> Response {
    if erlaubt.is_some_and(|liste| !liste.contains(&name.as_str())) {
        let text = format!("Unbekannter Befehl: {name}");
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "fehler": text }))).into_response();
    }
    match ausfuehren(z, &name, a).await {
        Ok(wert) => Json(wert).into_response(),
        Err(text) => (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "fehler": text }))).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade_ausserhalb_werden_abgelehnt() {
        let dir = tempfile::tempdir().unwrap();
        let basis = dir.path().join("vorlagen");
        std::fs::create_dir_all(basis.join("unter")).unwrap();
        std::fs::write(basis.join("unter/a.svg"), "x").unwrap();
        std::fs::write(dir.path().join("geheim.txt"), "x").unwrap();
        assert!(im_ordner(&basis, &basis.join("unter/a.svg")).is_ok());
        assert!(im_ordner(&basis, &basis.join("unter/../../geheim.txt")).is_err(), "kein Ausbruch mit ..");
        assert!(im_ordner(&basis, &dir.path().join("geheim.txt")).is_err());
        assert!(im_ordner(&basis, &basis.join("fehlt.svg")).is_err());
    }
}
