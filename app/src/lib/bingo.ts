// Online-Bingo im Browser (Server: crates/tz-web/src/bingo.rs).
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
  modus: BingoModus;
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

const LEITUNG_HEADER = "x-bingo-leitung";
const TEILNAHME_HEADER = "x-bingo-teilnahme";
/** Pause nach einem Verbindungsfehler, bevor die Live-Abfrage es erneut versucht. */
const WIEDERHOLEN_MS = 3000;

async function anfrage<T>(
  methode: "GET" | "POST",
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

export function leitungsLink(token: string): string {
  return `${location.origin}/bingo#l=${token}`;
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
export function teilnahmeLink(token: string, basis: string | null = null): string {
  return `${basis ?? location.origin}/bingo#t=${token}`;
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

/** Spielsitzung anlegen (braucht die Anmeldung mit Zugangscode); liefert das Leitungs-Token. */
export async function sitzungAnlegen(zeichen: SpielZeichen[], modus: BingoModus): Promise<string> {
  const r = await anfrage<{ leitung: string }>("POST", "/api/bingo/sitzung", {}, { zeichen, modus });
  return r.leitung;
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
