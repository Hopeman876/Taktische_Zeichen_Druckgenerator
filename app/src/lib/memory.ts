// Online-Memory im Browser (Server: crates/tz-server/src/memory.rs, Regeln in partie.rs).
// Sitzung, Teilnahme-Link, Live-Abfrage und Uebersicht teilt sich das Spiel mit dem Online-Bingo
// (lib/bingo.ts). Tokens stehen nur im URL-Fragment (#l=... Leitung, #t=... Teilnahme).

import { anfrage, leitungMerken, LEITUNG_HEADER, TEILNAHME_HEADER } from "./bingo";
import { TEAM_BLAU, TEAM_ORANGE } from "./farben";
import type { SpielZeichen } from "./types";

export type MemoryModus = "einzeln" | "teams";

/** Haeufige Wortteile langer Fahrzeug- und Einheitennamen, vor denen getrennt werden darf. */
const WORTTEILE =
  /kraftwagen|lastwagen|leitwagen|wagen|lösch(?=fahrzeug)|fahrzeug|gruppe|transport|leistung|führer|führung|stelle|einheit|staffel|abteilung|bereitschaft|anhänger|container|trupp|dienst/gi;
/** So viele Buchstaben stehen mindestens vor einer Trennstelle. */
const WORTANFANG = /\p{L}{3}$/u;
const WEICHES_TRENNZEICHEN = "\u00AD";

/** Setzt weiche Trennstellen: nicht jeder Browser trennt Deutsch, lange Namen blieben auf kleinen Karten winzig. */
export function trennbar(name: string): string {
  return name.replace(WORTTEILE, (teil: string, stelle: number) =>
    WORTANFANG.test(name.slice(0, stelle)) ? WEICHES_TRENNZEICHEN + teil : teil,
  );
}

export const MODI: { id: MemoryModus; label: string; text: string }[] = [
  { id: "einzeln", label: "Jeder für sich", text: "Alle decken reihum Karten auf und sammeln eigene Paare" },
  { id: "teams", label: "Zwei Teams", text: "Zwei Teams wechseln sich ab, jeder im Team darf aufdecken" },
];

/** Grenzen wie im Server (memory.rs). */
export const PAARE_MIN = 2;
export const PAARE_MAX = 32;
export const SEKUNDEN_MIN = 1;
export const SEKUNDEN_MAX = 20;
/** Ab so vielen Mitspielern dauert es lange, bis jeder drankommt. */
export const VIELE_MITSPIELER = 8;

/**
 * Farben der Parteien in Zugreihenfolge (Teams: die ersten beiden, wie bei Schiffe versenken). Gelb und Rot fehlen bewusst: Gelb
 * steht fuer gerade aufgedeckte Karten, Rot waere von Orange kaum zu unterscheiden.
 */
const FARBEN = [TEAM_BLAU, TEAM_ORANGE, "#15803d", "#7e22ce", "#be185d", "#0f766e", "#7c4a1e", "#475569"];

export type Seite = "zeichen" | "gegenstueck";

export interface KartenZeile {
  /** Nur bei offenen Karten. */
  zeichen: number | null;
  seite: Seite | null;
  /** Partei, der das gefundene Paar gehoert. */
  partei: number | null;
}

export interface Partei {
  id: number;
  name: string;
  paare: number;
  /** Waehrend der Runde entfernt. */
  weg: boolean;
}

export interface Fund {
  zeichen: number;
  partei: number;
  /** Wer aufgedeckt hat (`null` = stellvertretend die Spielleitung). */
  von: string | null;
}

export interface RundeZeile {
  nr: number;
  laeuft: boolean;
  teams: boolean;
  karten: KartenZeile[];
  parteien: Partei[];
  am_zug: number | null;
  /** Offene Karten in der Reihenfolge des Aufdeckens. */
  offen: number[];
  /** Zwei nicht passende Karten liegen offen und werden gleich verdeckt. */
  wartet: boolean;
  gefunden: Fund[];
  zuege: number;
  /** Alle Paare gefunden (sonst vorzeitig beendet). */
  fertig: boolean;
  sieger: number[];
}

/** Motiv eines Paares: das Zeichen und sein Gegenstueck (hinterlegtes Bild, sonst der Name). */
export interface Motiv {
  zeichen: number;
  name: string;
  bild: string;
  paarbild: string | null;
}

export type Motive = Record<number, Motiv>;

export interface TeamZeile {
  name: string;
  siege: number;
  mitglieder: number;
}

export interface LeitungAnsicht {
  stand: number;
  id: string;
  modus: MemoryModus;
  bezeichnung: string;
  teilnahme: string;
  teams: [TeamZeile, TeamZeile];
  teilnehmer: { id: number; name: string; team: 0 | 1; uebernahme: boolean; siege: number }[];
  runde: RundeZeile | null;
  einstellungen: { paare: number; sekunden: number; bilder: boolean };
  anzahl_zeichen: number;
  /** Zeichen im Vorrat mit hinterlegtem Bild. */
  anzahl_bilder: number;
  max_teilnehmer: number;
  app_url: string | null;
}

export interface SpielerAnsicht {
  stand: number;
  modus: MemoryModus;
  ich: { name: string; team: 0 | 1; status: "aktiv" | "uebernahme"; partei: number | null } | null;
  teams: [TeamZeile, TeamZeile];
  mitspieler: number;
  runde: RundeZeile | null;
}

export type Aktion =
  | { aktion: "bezeichnung"; bezeichnung: string }
  | { aktion: "modus"; modus: MemoryModus }
  | { aktion: "teams"; namen: [string, string] }
  | { aktion: "entfernen"; teilnehmer: number }
  | { aktion: "uebernahme"; teilnehmer: number; erlauben: boolean }
  | { aktion: "team"; teilnehmer: number; team: 0 | 1 }
  | { aktion: "starten"; paare: number; sekunden: number; bilder: boolean }
  | { aktion: "aufdecken"; karte: number }
  | { aktion: "weiter" }
  | { aktion: "runde_beenden" }
  | { aktion: "sitzung_beenden" };

/**
 * Spielsitzung anlegen (braucht die Anmeldung mit Zugangscode); liefert das Leitungs-Token und
 * merkt den Leitungslink in diesem Browser.
 */
export async function sitzungAnlegen(zeichen: SpielZeichen[], bezeichnung: string, modus: MemoryModus): Promise<string> {
  const r = await anfrage<{ leitung: string; id: string }>("POST", "/api/memory/sitzung", {}, { zeichen, bezeichnung, modus });
  leitungMerken(r.id, r.leitung);
  return r.leitung;
}

export function leitungApi(token: string) {
  const kopf = { [LEITUNG_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<LeitungAnsicht>("GET", `/api/memory/leitung${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    motive: () => anfrage<Motiv[]>("GET", "/api/memory/leitung/motive", kopf),
    aktion: (a: Aktion) => anfrage<{ ok: boolean }>("POST", "/api/memory/leitung/aktion", kopf, a),
    qr: (text: string) => anfrage<{ svg: string }>("POST", "/api/memory/leitung/qr", kopf, { text }),
  };
}

/** Schnittstelle der Leitungsseite (die Tour setzt dafuer Beispieldaten ein). */
export type MemoryLeitungApi = ReturnType<typeof leitungApi>;

export function spielerApi(token: string) {
  const kopf = { [TEILNAHME_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<SpielerAnsicht>("GET", `/api/memory/spieler${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    motive: () => anfrage<Motiv[]>("GET", "/api/memory/spieler/motive", kopf),
    beitreten: (name: string, team: 0 | 1 | null) =>
      anfrage<{ status: "aktiv" | "uebernahme" }>("POST", "/api/memory/beitreten", kopf, { name, team }),
    aufdecken: (karte: number) => anfrage<{ ok: boolean }>("POST", "/api/memory/spieler/aufdecken", kopf, { karte }),
  };
}

/**
 * Das zuletzt gefundene Paar, solange es noch gezeigt wird: bis zur naechsten Karte, dem naechsten Zug
 * oder (am Ende) dauerhaft.
 */
export function gezeigtesPaar(runde: RundeZeile): RundeZeile["gefunden"][number] | undefined {
  const letzter = runde.gefunden[runde.gefunden.length - 1];
  if (!letzter || runde.offen.length > 0) return undefined;
  return letzter.partei === runde.am_zug || !runde.laeuft ? letzter : undefined;
}

/** Farbe einer Partei in dieser Runde. */
export function parteiFarbe(runde: RundeZeile, id: number): string {
  const i = runde.parteien.findIndex((p) => p.id === id);
  return FARBEN[Math.max(0, i) % FARBEN.length];
}

export function teamFarbe(team: 0 | 1): string {
  return FARBEN[team];
}

export function parteiName(runde: RundeZeile, id: number | null): string {
  return runde.parteien.find((p) => p.id === id)?.name ?? "";
}

/** Ergebnistext einer beendeten Runde. */
export function endeText(runde: RundeZeile): string {
  if (!runde.fertig) return "Die Runde wurde vorzeitig beendet.";
  const namen = runde.sieger.map((id) => parteiName(runde, id));
  const paare = runde.parteien.find((p) => p.id === runde.sieger[0])?.paare ?? 0;
  const mit = `mit ${paare} ${paare === 1 ? "Paar" : "Paaren"}`;
  if (namen.length === 1) return `${namen[0]} gewinnt ${mit}!`;
  return `Gleichstand ${mit}: ${namen.join(", ")}`;
}

/** Motive nach Zeichen-Nummer. */
export function motiveNachNummer(liste: Motiv[]): Motive {
  return Object.fromEntries(liste.map((m) => [m.zeichen, m]));
}
