// Online-Bingo im Browser (Server: crates/tz-server/src/bingo.rs) und die gemeinsamen Teile aller
// Online-Spiele (Anfragen, Live-Abfrage, Sitzungs-Uebersicht, gemerkte Leitungslinks).
// Tokens stehen nur im URL-Fragment (#l=... Leitung, #t=... Teilnahme) und gehen als Header
// an den Server - so tauchen sie weder in Server-Logs noch in Referrern auf.

import type { SpielZeichen } from "./types";

export type BingoModus = "vor_ort" | "verteilt";

export const MODI: { id: BingoModus; label: string; text: string }[] = [
  { id: "vor_ort", label: "Vor Ort", text: "Gezogene Zeichen nur bei der Spielleitung (z. B. Beamer)" },
  { id: "verteilt", label: "Verteilt", text: "Gezogene Zeichen auch auf allen Handys" },
];

export interface BingoZeichen {
  nr: number;
  name: string | null;
  bild: string;
}

export interface TeilnehmerZeile {
  id: number;
  name: string;
  aktiv: boolean;
  uebernahme: boolean;
  karte: boolean;
  /** Felder mit gezogenem Zeichen (ohne Joker). */
  treffer: number;
  /** Felder mit Zeichen (ohne Joker). */
  felder_anzahl: number;
  markiert: number;
  /** Markiert und gezogen. */
  richtig: number;
  /** Markiert, aber nicht gezogen. */
  falsch: number;
  /** Volle Reihe aus gezogenen Zeichen (auch ohne Markierung). */
  gewonnen: boolean;
  /** Eine volle Reihe ist richtig markiert: ein Bingo-Ruf waere gueltig. */
  bingo_markiert: boolean;
  felder: (number | null)[];
  markierte: number[];
}

export interface MeldungZeile {
  id: number;
  teilnehmer: number;
  name: string;
  nach_ziehung: number;
  gueltig: boolean;
}

export interface RundenAnsicht {
  nr: number;
  groesse: number;
  joker: boolean;
  laeuft: boolean;
  zeichen: number[];
  gezogen: number[];
}

export interface LeitungAnsicht {
  stand: number;
  /** Kennung der Spielsitzung (fuer die Uebersicht). */
  id: string;
  modus: BingoModus;
  bezeichnung: string;
  teilnahme: string;
  teilnehmer: TeilnehmerZeile[];
  runde: RundenAnsicht | null;
  meldungen: MeldungZeile[];
  max_teilnehmer: number;
  /** Oeffentliche Adresse aus `APP_URL`, sonst null (dann gilt die aufgerufene Adresse). */
  app_url: string | null;
}

export type SpielerStatus = "wartend" | "aktiv" | "uebernahme";

export interface SpielerAnsicht {
  stand: number;
  modus: BingoModus;
  ich: { name: string; status: SpielerStatus } | null;
  runde_laeuft: boolean;
  runde: {
    nr: number;
    groesse: number;
    laeuft: boolean;
    felder: (number | null)[];
    markiert: number[];
    anzahl_gezogen: number;
    gezogen: { nr: number; name: string }[] | null;
    meldung: boolean | null;
  } | null;
  mitspieler: number;
}

export type Aktion =
  | { aktion: "modus"; modus: BingoModus }
  | { aktion: "bezeichnung"; bezeichnung: string }
  | { aktion: "entfernen"; teilnehmer: number }
  | { aktion: "uebernahme"; teilnehmer: number; erlauben: boolean }
  | { aktion: "starten"; groesse: number; joker: boolean; zeichen: number[] }
  | { aktion: "ziehen" }
  | { aktion: "runde_beenden" }
  | { aktion: "sitzung_beenden" };

/** Fehler einer Bingo-Anfrage mit HTTP-Status (404 = Sitzung gibt es nicht mehr). */
export class BingoFehler extends Error {
  constructor(
    public status: number,
    text: string,
  ) {
    super(text);
  }
}

export const LEITUNG_HEADER = "x-bingo-leitung";
export const TEILNAHME_HEADER = "x-bingo-teilnahme";
/** Pause nach einem Verbindungsfehler, bevor die Live-Abfrage es erneut versucht. */
const WIEDERHOLEN_MS = 3000;

export async function anfrage<T>(
  methode: "GET" | "POST" | "DELETE",
  pfad: string,
  kopf: Record<string, string>,
  body?: unknown,
  signal?: AbortSignal,
): Promise<T> {
  const antwort = await fetch(pfad, {
    signal,
    method: methode,
    headers: { ...kopf, ...(body === undefined ? {} : { "Content-Type": "application/json" }) },
    body: body === undefined ? undefined : JSON.stringify(body),
    credentials: "same-origin",
    cache: "no-store",
  });
  const text = await antwort.text();
  const daten: unknown = text ? JSON.parse(text) : null;
  if (!antwort.ok) {
    const meldung = (daten as { fehler?: string } | null)?.fehler ?? `Fehler ${antwort.status}`;
    throw new BingoFehler(antwort.status, meldung);
  }
  return daten as T;
}

/** Token aus dem URL-Fragment: `#l=...` (Leitung) oder `#t=...` (Teilnahme). */
export function tokenAusAdresse(): { art: "leitung" | "teilnahme"; token: string } | null {
  const p = new URLSearchParams(location.hash.slice(1));
  const l = p.get("l");
  if (l) return { art: "leitung", token: l };
  const t = p.get("t");
  if (t) return { art: "teilnahme", token: t };
  return null;
}

/** Online-Spiele mit Spielsitzung (gemeinsame Uebersicht). */
export type OnlineSpiel = "bingo" | "schiffe";

/** Seite des Online-Spiels (`/bingo` bzw. `/schiffe`). */
export function spielPfad(spiel: OnlineSpiel): string {
  return spiel === "schiffe" ? "/schiffe" : "/bingo";
}

export function leitungsLink(token: string, spiel: OnlineSpiel = "bingo"): string {
  return `${location.origin}${spielPfad(spiel)}#l=${token}`;
}

/** Eine Reihe der Karte: Feld-Indizes und Bezeichnung fuer die Anzeige. */
export interface KartenReihe {
  felder: number[];
  name: string;
}

/** Alle Reihen, Spalten und Diagonalen einer Karte mit `groesse` x `groesse` Feldern. */
export function reihen(groesse: number): KartenReihe[] {
  const r: KartenReihe[] = [];
  const bereich = [...Array(groesse).keys()];
  for (const z of bereich) r.push({ felder: bereich.map((s) => z * groesse + s), name: `Reihe ${z + 1}` });
  for (const s of bereich) r.push({ felder: bereich.map((z) => z * groesse + s), name: `Spalte ${s + 1}` });
  r.push({ felder: bereich.map((i) => i * groesse + i), name: "Diagonale ↘ (links oben nach rechts unten)" });
  r.push({ felder: bereich.map((i) => i * groesse + (groesse - 1 - i)), name: "Diagonale ↙ (rechts oben nach links unten)" });
  return r;
}

/**
 * Erste Reihe, deren Felder alle `ok` sind (der Joker zaehlt immer). Fuer die Anzeige im
 * Meldungs-Fenster; die verbindliche Pruefung macht der Server.
 */
export function findeReihe(felder: (number | null)[], groesse: number, ok: (feld: number) => boolean): KartenReihe | null {
  return reihen(groesse).find((r) => r.felder.every((f) => felder[f] === null || ok(f))) ?? null;
}

/** Teilnahme-Link; `basis` = oeffentliche Adresse (APP_URL), sonst die aufgerufene Adresse. */
export function teilnahmeLink(token: string, basis: string | null = null, spiel: OnlineSpiel = "bingo"): string {
  return `${basis ?? location.origin}${spielPfad(spiel)}#t=${token}`;
}

/** Private Netze und localhost: von aussen (Mobilfunk) nicht erreichbar. */
const LOKALE_ADRESSE = /^(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|\[?::1\]?$|[^.]+$|.*\.local$)/;

/** Zeigt die Adresse auf ein lokales Netz (nur im WLAN erreichbar)? */
export function istLokal(adresse: string): boolean {
  try {
    return LOKALE_ADRESSE.test(new URL(adresse).hostname);
  } catch {
    return false;
  }
}

/**
 * Text in die Zwischenablage. `navigator.clipboard` gibt es nur ueber HTTPS (und localhost);
 * im LAN ueber http:// hilft der aeltere Weg ueber ein unsichtbares Textfeld.
 */
export async function kopieren(text: string): Promise<boolean> {
  if (navigator.clipboard && window.isSecureContext) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // weiter mit dem Ersatzweg
    }
  }
  const feld = document.createElement("textarea");
  feld.value = text;
  feld.setAttribute("readonly", "");
  feld.style.position = "fixed";
  feld.style.opacity = "0";
  document.body.appendChild(feld);
  feld.select();
  let ok = false;
  try {
    ok = document.execCommand("copy");
  } catch {
    ok = false;
  }
  feld.remove();
  return ok;
}

/** Laengste Bezeichnung einer Spielsitzung (wie MAX_BEZEICHNUNG im Server). */
export const MAX_BEZEICHNUNG = 60;

/**
 * Spielsitzung anlegen (braucht die Anmeldung mit Zugangscode); liefert das Leitungs-Token.
 * Der Leitungslink wird in diesem Browser gemerkt, damit die Uebersicht ihn wieder oeffnen kann.
 */
export async function sitzungAnlegen(zeichen: SpielZeichen[], modus: BingoModus, bezeichnung: string): Promise<string> {
  const r = await anfrage<{ leitung: string; id: string }>("POST", "/api/bingo/sitzung", {}, { zeichen, modus, bezeichnung });
  leitungMerken(r.id, r.leitung);
  return r.leitung;
}

/** Zeile der Sitzungs-Uebersicht (Zeiten in Unix-Sekunden). */
export interface SitzungInfo {
  id: string;
  spielart: OnlineSpiel;
  bezeichnung: string;
  /** Nur Bingo (Schiffe versenken: leer). */
  modus: BingoModus | "";
  angelegt: number;
  /** Letzte Aktivitaet. */
  aktiv: number;
  teilnehmer: number;
  runden: number;
  runde_laeuft: boolean;
  /** Der Server kennt den Leitungslink: „Öffnen“ geht auf jedem Gerät. */
  oeffnen: boolean;
}

export interface SitzungsUebersicht {
  sitzungen: SitzungInfo[];
  /** Tage ohne Aktivitaet bis zum automatischen Loeschen. */
  inaktiv_tage: number;
}

/** Alle Spielsitzungen (braucht die Anmeldung mit Zugangscode). */
export function sitzungenLaden(): Promise<SitzungsUebersicht> {
  return anfrage<SitzungsUebersicht>("GET", "/api/bingo/sitzungen", {});
}

/**
 * Leitungs-Token einer Spielsitzung vom Server holen (braucht die Anmeldung mit Zugangscode)
 * und in diesem Browser merken.
 */
export async function leitungHolen(id: string): Promise<string> {
  const r = await anfrage<{ leitung: string }>("GET", `/api/bingo/sitzungen/${encodeURIComponent(id)}/leitung`, {});
  leitungMerken(id, r.leitung);
  return r.leitung;
}

/** Spielsitzung loeschen (braucht die Anmeldung mit Zugangscode). */
export async function sitzungLoeschen(id: string): Promise<void> {
  await anfrage<{ ok: boolean }>("DELETE", `/api/bingo/sitzungen/${encodeURIComponent(id)}`, {});
  leitungVergessen(id);
}

// Gemerkte Leitungslinks in diesem Browser (localStorage): Oeffnen ohne Anfrage an den Server.
const GEMERKT_SCHLUESSEL = "tzdg-bingo-leitung";

/** Gemerkte Leitungs-Tokens je Sitzungs-Kennung. */
export function gemerkteLeitungen(): Record<string, string> {
  try {
    const wert: unknown = JSON.parse(localStorage.getItem(GEMERKT_SCHLUESSEL) ?? "{}");
    if (!wert || typeof wert !== "object" || Array.isArray(wert)) return {};
    return Object.fromEntries(Object.entries(wert).filter((e): e is [string, string] => typeof e[1] === "string"));
  } catch {
    return {};
  }
}

function gemerktSpeichern(liste: Record<string, string>): void {
  try {
    localStorage.setItem(GEMERKT_SCHLUESSEL, JSON.stringify(liste));
  } catch {
    // Speicher voll oder gesperrt (privates Fenster): dann eben ohne „Öffnen“
  }
}

export function leitungMerken(id: string, token: string): void {
  const liste = gemerkteLeitungen();
  if (liste[id] === token) return;
  gemerktSpeichern({ ...liste, [id]: token });
}

export function leitungVergessen(id: string): void {
  const liste = gemerkteLeitungen();
  if (!(id in liste)) return;
  delete liste[id];
  gemerktSpeichern(liste);
}

/** Gemerkte Links von Sitzungen entfernen, die es nicht mehr gibt. */
export function gemerkteAbgleichen(vorhanden: string[]): void {
  const ids = new Set(vorhanden);
  const liste = gemerkteLeitungen();
  const bleibt = Object.fromEntries(Object.entries(liste).filter(([id]) => ids.has(id)));
  if (Object.keys(bleibt).length !== Object.keys(liste).length) gemerktSpeichern(bleibt);
}

export function leitungApi(token: string) {
  const kopf = { [LEITUNG_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<LeitungAnsicht>("GET", `/api/bingo/leitung${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    zeichen: () => anfrage<BingoZeichen[]>("GET", "/api/bingo/leitung/zeichen", kopf),
    aktion: (a: Aktion) => anfrage<{ ok: boolean }>("POST", "/api/bingo/leitung/aktion", kopf, a),
    qr: (text: string) => anfrage<{ svg: string }>("POST", "/api/bingo/leitung/qr", kopf, { text }),
  };
}

/** Schnittstelle der Leitungsseite (die Tour setzt dafuer Beispieldaten ein). */
export type BingoLeitungApi = ReturnType<typeof leitungApi>;

export function spielerApi(token: string) {
  const kopf = { [TEILNAHME_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<SpielerAnsicht>("GET", `/api/bingo/spieler${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    bilder: () => anfrage<BingoZeichen[]>("GET", "/api/bingo/spieler/bilder", kopf),
    beitreten: (name: string) => anfrage<{ status: SpielerStatus }>("POST", "/api/bingo/beitreten", kopf, { name }),
    markieren: (feld: number) => anfrage<{ ok: boolean }>("POST", "/api/bingo/spieler/markieren", kopf, { feld }),
    bingo: () => anfrage<{ gueltig: boolean }>("POST", "/api/bingo/spieler/bingo", kopf),
  };
}

/** Steuerung einer Live-Ansicht. */
export interface Verfolgung {
  /** Beendet die Abfragen (beim Verlassen der Seite). */
  stopp: () => void;
  /** Bricht die laufende Abfrage ab und laedt sofort neu (z. B. nach dem Beitreten). */
  neuLaden: () => void;
}

/**
 * Haelt eine Ansicht live: fragt mit dem letzten Stand, der Server antwortet bei einer
 * Aenderung sofort, sonst nach spaetestens 25 s.
 * `ende` wird bei 404 (Sitzung beendet) aufgerufen, `fehler` bei anderen Fehlern.
 */
export function folgen<T extends { stand: number }>(
  lesen: (stand: number | null, signal: AbortSignal) => Promise<T>,
  neu: (ansicht: T) => void,
  ende: () => void,
  fehler: (text: string | null) => void,
): Verfolgung {
  let aktiv = true;
  let stand: number | null = null;
  let abbruch = new AbortController();
  void (async () => {
    while (aktiv) {
      const eigener = abbruch;
      try {
        const a = await lesen(stand, eigener.signal);
        if (!aktiv) break;
        if (eigener.signal.aborted) continue;
        stand = a.stand;
        fehler(null);
        neu(a);
      } catch (e) {
        if (!aktiv) break;
        if (eigener.signal.aborted) continue;
        if (e instanceof BingoFehler && e.status === 404) {
          ende();
          break;
        }
        fehler(e instanceof Error ? e.message : String(e));
        await new Promise((r) => setTimeout(r, WIEDERHOLEN_MS));
      }
    }
  })();
  return {
    stopp: () => {
      aktiv = false;
      abbruch.abort();
    },
    neuLaden: () => {
      stand = null;
      const alt = abbruch;
      abbruch = new AbortController();
      alt.abort();
    },
  };
}

/** Fehlertext fuer die Anzeige. */
export function fehlerText(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
