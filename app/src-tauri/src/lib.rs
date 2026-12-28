//! Tauri-Backend: duenne Schicht zwischen Oberflaeche (Svelte) und `tz-core`.
//!
//! Alle rechenintensiven Kommandos laufen ueber `spawn_blocking`, damit die
//! Oberflaeche nie blockiert.

mod protokoll;
mod umzug;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use tz_befehle::sets::{SetInhalt, SetName, SetZeile, Setdatei, SETS_DATEI};
use tz_befehle::{
    fehler, AppEinstellungen, AppInfo, BefehlErgebnis as CmdResult, MassblattAntwort, Ordner, Plattform,
    SpielRasterAntwort, SpielVorschauAntwort, UebersichtTeil, UebersichtVorschau, VorschauAntwort,
    EINSTELLUNGEN_DATEI,
};
use tz_core::beispiele::BEISPIEL_ORDNER;
use tz_core::compose::ZeichenSpec;
use tz_core::config::DruckConfig;
use tz_core::export::bogen::BogenLayout;
use tz_core::fonts::Fonts;
use tz_core::job::{
    self, ExportAuftrag, ExportBericht, Fortschritt, GrafikCache, PostenPruefung, SchriftProblem,
};
use tz_core::katalog::{self, Kategorie, VorlageInfo, VorlageRef};
use tz_core::spiel::{self, SpielAuftrag, SpielZeichen, Spielart};
use tz_core::uebersicht::{
    self, GesuchteVorlage, GrafikStatus, Uebersicht, UebersichtAuftrag, Vorlagensuche,
};

/// Standard-Ordnernamen (kompatibel zur portablen Python-Version).
const VORLAGEN_ORDNER: &str = "Taktische_Zeichen_Grafikvorlagen";
const AUSGABE_ORDNER: &str = "Taktische_Zeichen_Ausgabe";
const SCHRIFTEN_ORDNER: &str = "fonts";
const FORTSCHRITT_EVENT: &str = "export-fortschritt";

/// Gemeinsamer Zustand.
struct AppState {
    basis: PathBuf,
    /// Ablage fuer settings.json und Logs (neben der EXE oder Fallback), gesetzt in `setup`.
    daten: OnceLock<PathBuf>,
    fonts: Arc<OnceLock<Fonts>>,
    cache: Arc<GrafikCache>,
    abbruch: Arc<AtomicBool>,
}

impl AppState {
    fn daten(&self) -> PathBuf {
        self.daten.get().cloned().unwrap_or_else(|| self.basis.clone())
    }

    fn fonts(&self) -> Fonts {
        let basis = self.basis.clone();
        self.fonts.get_or_init(|| Fonts::system_mit_ordner(&basis.join(SCHRIFTEN_ORDNER))).clone()
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> CmdResult<T> + Send + 'static) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(fehler)?
}

fn einstellungen_pfad(state: &AppState) -> PathBuf {
    state.daten().join(EINSTELLUNGEN_DATEI)
}

// ---------------------------------------------------------------------------------------------
// Kommandos
// ---------------------------------------------------------------------------------------------

#[tauri::command]
fn app_info(state: State<'_, AppState>) -> AppInfo {
    tz_befehle::app_info(
        Plattform::Desktop,
        Ordner {
            vorlagen: state.basis.join(VORLAGEN_ORDNER),
            ausgabe: state.basis.join(AUSGABE_ORDNER),
            daten: state.daten(),
        },
    )
}

#[tauri::command]
fn einstellungen_laden(state: State<'_, AppState>) -> CmdResult<AppEinstellungen> {
    Ok(tz_befehle::einstellungen_laden(&einstellungen_pfad(&state)))
}

#[tauri::command]
fn einstellungen_speichern(state: State<'_, AppState>, einstellungen: AppEinstellungen) -> CmdResult<()> {
    tz_befehle::einstellungen_speichern(&einstellungen_pfad(&state), &einstellungen)
}

#[tauri::command]
fn config_pruefen(config: DruckConfig) -> Vec<String> {
    config.pruefe()
}

#[tauri::command]
fn bogen_layout(config: DruckConfig) -> CmdResult<BogenLayout> {
    BogenLayout::berechne(&config).map_err(fehler)
}

/// Raster der Spielkarten auf A4 (Karten je Seite) fuer die aktuelle Konfiguration.
#[tauri::command]
fn spiel_raster(art: Spielart, config: DruckConfig, anzahl: usize) -> CmdResult<SpielRasterAntwort> {
    tz_befehle::spiel_raster(art, &config, anzahl)
}

#[tauri::command]
async fn spiel_vorschau(
    state: State<'_, AppState>,
    art: Spielart,
    zeichen: Vec<SpielZeichen>,
    config: DruckConfig,
    seite: usize,
    dpi: f64,
) -> CmdResult<SpielVorschauAntwort> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || tz_befehle::spiel_vorschau(art, &zeichen, &config, seite, dpi, &fonts, &cache)).await
}

#[tauri::command]
async fn massblatt_vorschau(
    state: State<'_, AppState>,
    zeichen: ZeichenSpec,
    config: DruckConfig,
    dpi: f64,
) -> CmdResult<MassblattAntwort> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || tz_befehle::massblatt_vorschau(&zeichen, &config, dpi, &fonts, &cache)).await
}

#[tauri::command]
async fn spiel_exportieren(
    app: AppHandle,
    state: State<'_, AppState>,
    auftrag: SpielAuftrag,
) -> CmdResult<ExportBericht> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    let abbruch = state.abbruch.clone();
    abbruch.store(false, Ordering::Relaxed);
    blocking(move || {
        let fortschritt = EventFortschritt { app, abbruch };
        spiel::exportiere_spiel(&auftrag, &fonts, &cache, &fortschritt).map_err(fehler)
    })
    .await
}

/// Am PC gelten gespeicherte Pfade ueberall, sonst zaehlen Kategorie und Name in `ordner`.
fn vorlagensuche(ordner: PathBuf) -> Vorlagensuche {
    Vorlagensuche { ordner, weitere: Vec::new(), nur_in_ordnern: false }
}

/// Sucht die Vorlagen aus Projekten und Sets anderer Rechner im eigenen Ordner.
#[tauri::command]
async fn vorlagen_finden(ordner: PathBuf, gesucht: Vec<GesuchteVorlage>) -> CmdResult<Vec<Option<PathBuf>>> {
    blocking(move || Ok(vorlagensuche(ordner).finde_alle(&gesucht))).await
}

// Zeichen-Sets: Die Server bieten dasselbe unter `/api/spiele/sets` an (Ablage in der Datenbank)

fn setdatei(state: &AppState) -> Setdatei {
    Setdatei { pfad: state.daten().join(SETS_DATEI) }
}

#[tauri::command]
fn sets_liste(state: State<'_, AppState>) -> CmdResult<Vec<SetZeile>> {
    setdatei(&state).liste()
}

#[tauri::command]
fn set_laden(state: State<'_, AppState>, id: i64, ordner: PathBuf) -> CmdResult<SetInhalt> {
    setdatei(&state).laden(&ordner, id)
}

#[tauri::command]
fn set_speichern(
    state: State<'_, AppState>,
    name: String,
    zeichen: Vec<SpielZeichen>,
    ordner: PathBuf,
) -> CmdResult<SetName> {
    setdatei(&state).speichern(&ordner, &name, &zeichen)
}

#[tauri::command]
fn set_umbenennen(state: State<'_, AppState>, id: i64, name: String) -> CmdResult<SetName> {
    setdatei(&state).umbenennen(id, &name)
}

#[tauri::command]
fn set_loeschen(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    setdatei(&state).loeschen(id)
}

#[tauri::command]
async fn uebersicht_pruefen(uebersicht: Uebersicht, ordner: PathBuf) -> CmdResult<Vec<GrafikStatus>> {
    blocking(move || Ok(tz_befehle::uebersicht_pruefen(&uebersicht, &vorlagensuche(ordner)))).await
}

#[tauri::command]
async fn uebersicht_vorschau(
    state: State<'_, AppState>,
    uebersicht: Uebersicht,
    ordner: PathBuf,
    teil: UebersichtTeil,
    seite: usize,
    dpi: f64,
) -> CmdResult<UebersichtVorschau> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || {
        let suche = vorlagensuche(ordner);
        tz_befehle::uebersicht_vorschau(&uebersicht, &suche, teil, seite, dpi, &fonts, &cache)
    })
    .await
}

#[tauri::command]
async fn uebersicht_exportieren(
    app: AppHandle,
    state: State<'_, AppState>,
    auftrag: UebersichtAuftrag,
) -> CmdResult<ExportBericht> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    let abbruch = state.abbruch.clone();
    abbruch.store(false, Ordering::Relaxed);
    blocking(move || {
        let fortschritt = EventFortschritt { app, abbruch };
        let suche = vorlagensuche(auftrag.vorlagen_ordner.clone());
        uebersicht::exportiere(&auftrag, &suche, &fonts, &cache, &fortschritt).map_err(fehler)
    })
    .await
}

#[tauri::command]
async fn katalog_laden(ordner: PathBuf) -> CmdResult<Kategorie> {
    blocking(move || katalog::scan(&ordner).map_err(fehler)).await
}

#[tauri::command]
async fn schriften(state: State<'_, AppState>) -> CmdResult<Vec<String>> {
    let fonts_lock = state.fonts.clone();
    let basis = state.basis.clone();
    blocking(move || {
        Ok(fonts_lock.get_or_init(|| Fonts::system_mit_ordner(&basis.join(SCHRIFTEN_ORDNER))).familien())
    })
    .await
}

#[tauri::command]
async fn vorschau(
    state: State<'_, AppState>,
    zeichen: ZeichenSpec,
    config: DruckConfig,
    schnittlinien: bool,
    max_px: u32,
) -> CmdResult<VorschauAntwort> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || tz_befehle::vorschau(&zeichen, &config, schnittlinien, max_px, &fonts, &cache)).await
}

#[tauri::command]
async fn beispiel_zeichen(state: State<'_, AppState>) -> CmdResult<Vec<VorlageInfo>> {
    let ordner = state.daten().join(BEISPIEL_ORDNER);
    blocking(move || tz_befehle::beispiel_zeichen(&ordner)).await
}

#[tauri::command]
async fn miniatur(state: State<'_, AppState>, pfad: PathBuf, max_px: u32) -> CmdResult<String> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || tz_befehle::miniatur(&pfad, max_px, &fonts, &cache)).await
}

/// Meldet den Export-Fortschritt als Event an die Oberflaeche.
struct EventFortschritt {
    app: AppHandle,
    abbruch: Arc<AtomicBool>,
}

#[derive(Clone, Serialize)]
struct FortschrittEvent {
    fertig: usize,
    gesamt: usize,
    schritt: String,
}

impl Fortschritt for EventFortschritt {
    fn melde(&self, fertig: usize, gesamt: usize, schritt: &str) {
        let _ =
            self.app.emit(FORTSCHRITT_EVENT, FortschrittEvent { fertig, gesamt, schritt: schritt.into() });
    }

    fn abgebrochen(&self) -> bool {
        self.abbruch.load(Ordering::Relaxed)
    }
}

#[tauri::command]
async fn exportieren(
    app: AppHandle,
    state: State<'_, AppState>,
    auftrag: ExportAuftrag,
) -> CmdResult<ExportBericht> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    let abbruch = state.abbruch.clone();
    abbruch.store(false, Ordering::Relaxed);
    blocking(move || {
        let fortschritt = EventFortschritt { app, abbruch };
        job::exportiere(&auftrag, &fonts, &cache, &fortschritt).map_err(fehler)
    })
    .await
}

/// Prueft alle Zeichen des Auftrags (lesbar? Hinweise?) fuer die Markierungen in der Liste.
#[tauri::command]
async fn auftrag_pruefen(
    state: State<'_, AppState>,
    zeichen: Vec<ZeichenSpec>,
    config: DruckConfig,
) -> CmdResult<Vec<PostenPruefung>> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || Ok(job::pruefe_auftrag(&zeichen, &config, &fonts, &cache))).await
}

/// Vorab-Pruefung: Welche Vorlagen verwenden nicht installierte Schriften?
#[tauri::command]
async fn schriften_pruefen(
    state: State<'_, AppState>,
    vorlagen: Vec<VorlageRef>,
) -> CmdResult<Vec<SchriftProblem>> {
    let fonts = state.fonts();
    let cache = state.cache.clone();
    blocking(move || Ok(job::pruefe_schriften(&vorlagen, &fonts, &cache))).await
}

/// Schriften-Check des Vorlagenordners.
#[tauri::command]
async fn schriften_bericht(
    state: State<'_, AppState>,
    ordner: PathBuf,
) -> CmdResult<tz_befehle::SchriftBerichtAntwort> {
    let fonts = state.fonts();
    blocking(move || tz_befehle::schriften_bericht(&ordner, &fonts)).await
}

/// Kopiert die benoetigten Schriftdateien in einen Ordner (z. B. fuer die NAS).
#[tauri::command]
async fn schriften_exportieren(
    state: State<'_, AppState>,
    ordner: PathBuf,
    ziel: PathBuf,
) -> CmdResult<tz_befehle::SchriftExportAntwort> {
    let fonts = state.fonts();
    blocking(move || tz_befehle::schriften_exportieren(&ordner, &ziel, &fonts)).await
}

#[tauri::command]
fn export_abbrechen(state: State<'_, AppState>) {
    state.abbruch.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn cache_leeren(state: State<'_, AppState>) {
    state.cache.leeren();
}

#[tauri::command]
fn pfad_oeffnen(pfad: PathBuf) -> CmdResult<()> {
    tauri_plugin_opener::open_path(&pfad, None::<&str>).map_err(fehler)
}

/// Oeffnet einen Ordner im Explorer und legt ihn vorher an, falls er noch fehlt
/// (z.B. der Ausgabeordner vor dem ersten Export).
#[tauri::command]
fn ordner_oeffnen(pfad: PathBuf) -> CmdResult<()> {
    std::fs::create_dir_all(&pfad).map_err(fehler)?;
    tauri_plugin_opener::open_path(&pfad, None::<&str>).map_err(fehler)
}

/// Empfohlene Schriftgroesse fuer eine Zeichenhoehe ("Schrift mitwachsen").
#[tauri::command]
fn schrift_empfehlung(hoehe_mm: f64) -> f64 {
    tz_core::config::empfohlene_schrift_pt(hoehe_mm)
}

#[tauri::command]
fn json_speichern(pfad: PathBuf, daten: serde_json::Value) -> CmdResult<()> {
    let text = serde_json::to_string_pretty(&daten).map_err(fehler)?;
    std::fs::write(&pfad, text).map_err(fehler)
}

#[tauri::command]
fn json_laden(pfad: PathBuf) -> CmdResult<serde_json::Value> {
    let text = std::fs::read_to_string(&pfad).map_err(fehler)?;
    serde_json::from_str(&text).map_err(fehler)
}

#[tauri::command]
fn ordner_existiert(pfad: PathBuf) -> bool {
    pfad.is_dir()
}

/// Ordner der ausfuehrbaren Datei (portable Nutzung wie bei der Python-Version).
fn basis_ordner() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn run() {
    let kontext = tauri::generate_context!();
    // Vor dem Fenster und vor dem Protokoll: die Meldungen folgen, sobald es laeuft
    let umzug = umzug::alte_daten_uebernehmen(&kontext.config().identifier, |name| std::env::var_os(name));
    let state = AppState {
        basis: basis_ordner(),
        daten: OnceLock::new(),
        fonts: Arc::new(OnceLock::new()),
        cache: Arc::new(GrafikCache::new()),
        abbruch: Arc::new(AtomicBool::new(false)),
    };
    // Schriften im Hintergrund vorladen (unter Windows einige 100 ms)
    {
        let fonts = state.fonts.clone();
        let basis = state.basis.clone();
        std::thread::spawn(move || {
            fonts.get_or_init(|| Fonts::system_mit_ordner(&basis.join(SCHRIFTEN_ORDNER)));
        });
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .setup(move |app| {
            let state = app.state::<AppState>();
            let daten = protokoll::daten_ordner(&state.basis, app.path().app_config_dir().ok());
            match protokoll::starte(&daten) {
                Ok(ordner) => log::info!(
                    "Start {} {} - Daten: {}, Logs: {}",
                    job::PROGRAMM,
                    job::VERSION,
                    daten.display(),
                    ordner.display()
                ),
                Err(e) => eprintln!("Log-Datei nicht anlegbar: {e}"),
            }
            for meldung in &umzug {
                log::info!("{meldung}");
            }
            let _ = state.daten.set(daten);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            einstellungen_laden,
            einstellungen_speichern,
            config_pruefen,
            bogen_layout,
            spiel_raster,
            spiel_vorschau,
            massblatt_vorschau,
            spiel_exportieren,
            vorlagen_finden,
            sets_liste,
            set_laden,
            set_speichern,
            set_umbenennen,
            set_loeschen,
            uebersicht_pruefen,
            uebersicht_vorschau,
            uebersicht_exportieren,
            katalog_laden,
            beispiel_zeichen,
            schriften,
            vorschau,
            miniatur,
            exportieren,
            schriften_pruefen,
            schriften_bericht,
            schriften_exportieren,
            auftrag_pruefen,
            export_abbrechen,
            cache_leeren,
            pfad_oeffnen,
            ordner_oeffnen,
            schrift_empfehlung,
            json_speichern,
            json_laden,
            ordner_existiert,
        ])
        .run(kontext)
        .expect("Fehler beim Start der Anwendung");
}
