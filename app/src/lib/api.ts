// Typisierte Wrapper um die Kommandos: Desktop-App ueber Tauri (src-tauri/src/lib.rs), im Browser
// ueber den Web-Server (crates/tz-web, gleiche Namen und Argumente).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppEinstellungen,
  AppInfo,
  BogenLayout,
  DruckConfig,
  ExportAuftrag,
  ExportBericht,
  Fortschritt,
  Kategorie,
  PostenPruefung,
  SchriftBericht,
  SchriftExport,
  SchriftProblem,
  SpielAuftrag,
  MassblattAntwort,
  SpielRasterAntwort,
  SpielVorschauAntwort,
  SpielZeichen,
  Spielart,
  Gespeichert,
  GrafikStatus,
  ProjektEintrag,
  Session,
  Uebersicht,
  UebersichtAuftrag,
  UebersichtEintrag,
  UebersichtSession,
  UebersichtTeil,
  UebersichtVorschau,
  VorlageInfo,
  VorlageRef,
  VorschauAntwort,
  ZeichenSpec,
} from "./types";

/** Laeuft die Oberflaeche in der Desktop-App (Tauri) oder im Browser (Web-Server tz-web)? */
export const istWeb = typeof window === "undefined" || !("__TAURI_INTERNALS__" in window);

/** Laeuft die Oberflaeche im Spiele-Server (spiele.html) statt im Druckgenerator? */
export const istSpieleServer =
  typeof document !== "undefined" && document.documentElement.dataset.anwendung === "spiele";

/** Wird aufgerufen, wenn der Web-Server die Sitzung nicht (mehr) kennt. */
let beiAbmeldung: () => void = () => {};
export function aufAbmeldung(cb: () => void): void {
  beiAbmeldung = cb;
}

/** Antwort des Web-Servers im Fehlerfall. */
interface FehlerAntwort {
  fehler?: string;
}

/** 401 unter diesen Pfaden heisst: Die Anmeldung ist abgelaufen. */
const ABMELDE_PFADE = ["/api/befehl/", "/api/spiele/", "/api/memory/"];

export async function webAnfrage<T>(methode: "GET" | "POST" | "DELETE", pfad: string, body?: unknown): Promise<T> {
  const antwort = await fetch(pfad, {
    method: methode,
    headers: body === undefined ? undefined : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    credentials: "same-origin",
  });
  const text = await antwort.text();
  const daten: unknown = text ? JSON.parse(text) : null;
  if (!antwort.ok) {
    if (antwort.status === 401 && ABMELDE_PFADE.some((p) => pfad.startsWith(p))) beiAbmeldung();
    throw (daten as FehlerAntwort | null)?.fehler ?? `Fehler ${antwort.status}`;
  }
  return daten as T;
}

/**
 * Fuellt Luecken in `wert` (null, leere oder ungueltige Zahlen) mit dem Wert aus `werk`.
 * Ein geleertes Zahlenfeld liefert in Svelte `null`; der Kern lehnt die ganze Konfiguration
 * dann ab ("invalid type: null, expected u32").
 */
export function fuelleLuecken<T>(wert: T, werk: T): T {
  if (werk === null || typeof werk !== "object" || Array.isArray(werk)) {
    if (wert === null || wert === undefined) return werk;
    if (typeof werk === "number" && (typeof wert !== "number" || !Number.isFinite(wert))) return werk;
    return wert;
  }
  if (wert === null || typeof wert !== "object" || Array.isArray(wert)) return werk;
  const aus: Record<string, unknown> = { ...(wert as Record<string, unknown>) };
  for (const [k, w] of Object.entries(werk as Record<string, unknown>)) aus[k] = fuelleLuecken(aus[k], w);
  return aus as T;
}

/** Werkseinstellungen (aus app_info) zum Auffuellen von Luecken vor jeder Anfrage. */
let werkseinstellungen: DruckConfig | null = null;
export function werkseinstellungenSetzen(w: DruckConfig): void {
  werkseinstellungen = w;
}

/** `config` (auch in `auftrag.config`) vor dem Senden lueckenlos machen. */
function argsBereinigen(args: Record<string, unknown>): Record<string, unknown> {
  if (!werkseinstellungen) return args;
  const w = werkseinstellungen;
  const aus = { ...args };
  if (aus.config) aus.config = fuelleLuecken(aus.config as DruckConfig, w);
  const auftrag = aus.auftrag as { config?: DruckConfig } | undefined;
  if (auftrag?.config) aus.auftrag = { ...auftrag, config: fuelleLuecken(auftrag.config, w) };
  return aus;
}

/** Ruft ein Kommando auf: in der Desktop-App ueber Tauri, im Browser ueber den Web-Server. */
function aufruf<T>(name: string, args: Record<string, unknown> = {}): Promise<T> {
  const a = argsBereinigen(args);
  return istWeb ? webAnfrage<T>("POST", `/api/befehl/${name}`, a) : invoke<T>(name, a);
}

/** Anmeldung am Web-Server (nur im Browser). */
export const zugang = {
  status: () => webAnfrage<{ angemeldet: boolean; app_name: string }>("GET", "/api/sitzung"),
  anmelden: (code: string) => webAnfrage<{ angemeldet: boolean }>("POST", "/api/anmelden", { code }),
  abmelden: () => webAnfrage<{ angemeldet: boolean }>("POST", "/api/abmelden", {}),
};

/** Gespeichertes Zeichen-Set. */
export interface ZeichenSet {
  id: number;
  name: string;
  anzahl: number;
  geaendert: number;
}

export interface ZeichenSetName {
  id: number;
  name: string;
}

/** Inhalt eines Sets; `fehlend` = Vorlagen, die es im Vorlagenordner nicht mehr gibt. */
export interface ZeichenSetInhalt {
  id: number;
  name: string;
  zeichen: SpielZeichen[];
  fehlend: string[];
}

/** Zeichen-Sets (nur Spiele-Server). */
/**
 * Zeichen-Sets: auf den Servern in der Datenbank (`/api/spiele/sets`), in der PC-App in einer Datei
 * neben den Einstellungen. `ordner` = Vorlagenordner; die Server kennen ihren selbst.
 */
export const zeichenSets = {
  liste: () => (istWeb ? webAnfrage<ZeichenSet[]>("GET", "/api/spiele/sets") : aufruf<ZeichenSet[]>("sets_liste")),
  laden: (id: number, ordner: string) =>
    istWeb
      ? webAnfrage<ZeichenSetInhalt>("GET", `/api/spiele/sets/${id}`)
      : aufruf<ZeichenSetInhalt>("set_laden", { id, ordner }),
  speichern: (name: string, zeichen: SpielZeichen[], ordner: string) =>
    istWeb
      ? webAnfrage<ZeichenSetName>("POST", "/api/spiele/sets", { name, zeichen })
      : aufruf<ZeichenSetName>("set_speichern", { name, zeichen, ordner }),
  umbenennen: (id: number, name: string) =>
    istWeb
      ? webAnfrage<ZeichenSetName>("POST", `/api/spiele/sets/${id}/name`, { name })
      : aufruf<ZeichenSetName>("set_umbenennen", { id, name }),
  loeschen: (id: number): Promise<unknown> =>
    istWeb ? webAnfrage<unknown>("DELETE", `/api/spiele/sets/${id}`) : aufruf<void>("set_loeschen", { id }),
};

/** Adresse zum Herunterladen einer Exportdatei oder eines Export-Ordners (als ZIP). */
export function downloadAdresse(pfad: string): string {
  return `/api/download?pfad=${encodeURIComponent(pfad)}`;
}

export const api = {
  appInfo: () => aufruf<AppInfo>("app_info"),
  einstellungenLaden: () => aufruf<AppEinstellungen>("einstellungen_laden"),
  einstellungenSpeichern: (einstellungen: AppEinstellungen) =>
    aufruf<void>("einstellungen_speichern", { einstellungen }),
  configPruefen: (config: DruckConfig) => aufruf<string[]>("config_pruefen", { config }),
  bogenLayout: (config: DruckConfig) => aufruf<BogenLayout>("bogen_layout", { config }),
  spielRaster: (art: Spielart, config: DruckConfig, anzahl: number) =>
    aufruf<SpielRasterAntwort>("spiel_raster", { art, config, anzahl }),
  spielVorschau: (art: Spielart, zeichen: SpielZeichen[], config: DruckConfig, seite: number, dpi: number) =>
    aufruf<SpielVorschauAntwort>("spiel_vorschau", { art, zeichen, config, seite, dpi }),
  massblattVorschau: (zeichen: ZeichenSpec, config: DruckConfig, dpi: number) =>
    aufruf<MassblattAntwort>("massblatt_vorschau", { zeichen, config, dpi }),
  spielExportieren: (auftrag: SpielAuftrag) => aufruf<ExportBericht>("spiel_exportieren", { auftrag }),
  uebersichtPruefen: (uebersicht: Uebersicht, ordner: string) =>
    aufruf<GrafikStatus[]>("uebersicht_pruefen", { uebersicht, ordner }),
  uebersichtVorschau: (uebersicht: Uebersicht, ordner: string, teil: UebersichtTeil, seite: number, dpi: number) =>
    aufruf<UebersichtVorschau>("uebersicht_vorschau", { uebersicht, ordner, teil, seite, dpi }),
  uebersichtExportieren: (auftrag: UebersichtAuftrag) =>
    aufruf<ExportBericht>("uebersicht_exportieren", { auftrag }),
  /** Dauerhaft gespeicherte Projekte (nur Web-App). */
  projekteListe: () => aufruf<ProjektEintrag[]>("projekte_liste"),
  projektLaden: (datei: string) => aufruf<Session>("projekt_laden", { datei }),
  projektSpeichern: (name: string, session: Session, ueberschreiben: boolean) =>
    aufruf<Gespeichert>("projekt_speichern", { name, session, ueberschreiben }),
  uebersichtenListe: () => aufruf<UebersichtEintrag[]>("uebersichten_liste"),
  uebersichtLaden: (datei: string) => aufruf<unknown>("uebersicht_laden", { datei }),
  uebersichtSpeichern: (name: string, session: UebersichtSession, ueberschreiben: boolean) =>
    aufruf<Gespeichert>("uebersicht_speichern", { name, session, ueberschreiben }),
  /** Sucht Vorlagen aus Dateien anderer Rechner im eigenen Ordner; `null` = nicht gefunden. */
  vorlagenFinden: (ordner: string, gesucht: { pfad: string; kategorie: string; name: string }[]) =>
    aufruf<(string | null)[]>("vorlagen_finden", { ordner, gesucht }),
  /** Generische Beispielzeichen fuer die Tour (wenn der Vorlagenordner leer ist). */
  beispielZeichen: () => aufruf<VorlageInfo[]>("beispiel_zeichen"),
  katalogLaden: (ordner: string) => aufruf<Kategorie>("katalog_laden", { ordner }),
  schriften: () => aufruf<string[]>("schriften"),
  vorschau: (zeichen: ZeichenSpec, config: DruckConfig, schnittlinien: boolean, maxPx: number) =>
    aufruf<VorschauAntwort>("vorschau", { zeichen, config, schnittlinien, maxPx }),
  miniatur: (pfad: string, maxPx: number) => aufruf<string>("miniatur", { pfad, maxPx }),
  exportieren: (auftrag: ExportAuftrag) => aufruf<ExportBericht>("exportieren", { auftrag }),
  auftragPruefen: (zeichen: ZeichenSpec[], config: DruckConfig) =>
    aufruf<PostenPruefung[]>("auftrag_pruefen", { zeichen, config }),
  schriftenBericht: (ordner: string) => aufruf<SchriftBericht>("schriften_bericht", { ordner }),
  schriftenExportieren: (ordner: string, ziel: string) =>
    aufruf<SchriftExport>("schriften_exportieren", { ordner, ziel }),
  schriftenPruefen: (vorlagen: VorlageRef[]) => aufruf<SchriftProblem[]>("schriften_pruefen", { vorlagen }),
  exportAbbrechen: () => aufruf<void>("export_abbrechen"),
  cacheLeeren: () => aufruf<void>("cache_leeren"),
  pfadOeffnen: (pfad: string) => aufruf<void>("pfad_oeffnen", { pfad }),
  ordnerOeffnen: (pfad: string) => aufruf<void>("ordner_oeffnen", { pfad }),
  schriftEmpfehlung: (hoeheMm: number) => aufruf<number>("schrift_empfehlung", { hoeheMm }),
  jsonSpeichern: (pfad: string, daten: unknown) => aufruf<void>("json_speichern", { pfad, daten }),
  jsonLaden: <T>(pfad: string) => aufruf<T>("json_laden", { pfad }),
  ordnerExistiert: (pfad: string) => aufruf<boolean>("ordner_existiert", { pfad }),
  aufFortschritt: (cb: (f: Fortschritt) => void): Promise<UnlistenFn> => {
    if (!istWeb) return listen<Fortschritt>("export-fortschritt", (e) => cb(e.payload));
    const quelle = new EventSource("/api/fortschritt");
    quelle.onmessage = (e: MessageEvent<string>) => cb(JSON.parse(e.data) as Fortschritt);
    return Promise.resolve(() => quelle.close());
  },
};

/** Fehlertext aus einer Tauri-Exception. */
export function fehlerText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}
