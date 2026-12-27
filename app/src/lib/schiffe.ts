// Online-Schiffe-versenken im Browser (Server: crates/tz-server/src/schiffe.rs).
// Sitzung, Teilnahme-Link, Live-Abfrage und Uebersicht teilt sich das Spiel mit dem Online-Bingo
// (lib/bingo.ts). Tokens stehen nur im URL-Fragment (#l=... Leitung, #t=... Teilnahme).

import { anfrage, leitungMerken, LEITUNG_HEADER, TEILNAHME_HEADER, type BingoZeichen } from "./bingo";
import { TEAM_BLAU, TEAM_ORANGE } from "./farben";
import type { SpielZeichen } from "./types";

/** Team-Nummer: 0 oder 1. */
export type Team = 0 | 1;

export const TEAMS: Team[] = [0, 1];

/** Farbe je Team auf Blatt, Punktestand und Historie. */
export const TEAM_FARBEN: Record<Team, string> = { 0: TEAM_BLAU, 1: TEAM_ORANGE };

/** Grenzen wie im Server (schiffe.rs, tz-core grenzen::QUIZ_SPALTEN). */
export const SPALTEN_MAX = 12;
export const ZEILEN_MAX = 8;
export const MIN_FELDER = 4;
export const STANDARD_ZEILEN = 4;
export const STANDARD_ZIEL = 5;
export const MAX_TEAMNAME = 30;

export function anderes(team: Team): Team {
  return team === 0 ? 1 : 0;
}

/** Wer ein Feld gewaehlt hat, fuer die Anzeige. */
export function gewaehltVon(s: SchussZeile): string {
  return s.von ?? "Spielleitung";
}

export type Ende = { art: "sieg"; team: Team } | { art: "unentschieden" };

export interface SchussZeile {
  id: number;
  /** Team, das das Feld gewaehlt hat. */
  team: Team;
  feld: number;
  /** Lage auf dem Blatt, z. B. „A4“. */
  lage: string;
  zeichen: number;
  /** `null` = die Leitung hat noch nicht entschieden. */
  treffer: boolean | null;
  /** Wer im Team gewaehlt hat (`null` = stellvertretend die Spielleitung). */
  von: string | null;
  /** Name des Zeichens (Teams: erst nach Rundenende). */
  name: string | null;
}

export interface RundeZeile {
  nr: number;
  spalten: number;
  zeilen: number;
  ziel: number;
  /** Zeichen-Nummer je Feld, zeilenweise. */
  felder: number[];
  laeuft: boolean;
  beginner: Team;
  am_zug: Team;
  treffer: [number, number];
  ende: Ende | null;
  /** Entschiedene Felder in Reihenfolge. */
  schuesse: SchussZeile[];
  offen: SchussZeile | null;
}

export interface MitgliedZeile {
  id: number;
  name: string;
  uebernahme: boolean;
}

export interface TeamZeile {
  name: string;
  siege: number;
  mitglieder: MitgliedZeile[];
}

export interface LeitungAnsicht {
  stand: number;
  id: string;
  bezeichnung: string;
  teilnahme: string;
  teams: [TeamZeile, TeamZeile];
  runde: RundeZeile | null;
  einstellungen: { spalten: number; zeilen: number; ziel: number };
  anzahl_zeichen: number;
  max_teilnehmer: number;
  app_url: string | null;
}

export interface TeamAnsicht {
  stand: number;
  ich: { name: string; team: Team; status: "aktiv" | "uebernahme" } | null;
  teams: [{ name: string; siege: number; mitglieder: number }, { name: string; siege: number; mitglieder: number }];
  runde_laeuft: boolean;
  runde: RundeZeile | null;
}

export type Aktion =
  | { aktion: "bezeichnung"; bezeichnung: string }
  | { aktion: "teams"; namen: [string, string] }
  | { aktion: "entfernen"; teilnehmer: number }
  | { aktion: "uebernahme"; teilnehmer: number; erlauben: boolean }
  | { aktion: "team"; teilnehmer: number; team: Team }
  | { aktion: "starten"; spalten: number; zeilen: number; ziel: number }
  | { aktion: "schiessen"; feld: number }
  | { aktion: "entscheiden"; treffer: boolean }
  | { aktion: "zuruecknehmen" }
  | { aktion: "korrigieren" }
  | { aktion: "runde_beenden" }
  | { aktion: "sitzung_beenden" };

/**
 * Spielsitzung anlegen (braucht die Anmeldung mit Zugangscode); liefert das Leitungs-Token und
 * merkt den Leitungslink in diesem Browser.
 */
export async function sitzungAnlegen(
  zeichen: SpielZeichen[],
  bezeichnung: string,
  ziel: number,
  spalten: number,
): Promise<string> {
  const r = await anfrage<{ leitung: string; id: string }>("POST", "/api/schiffe/sitzung", {}, {
    zeichen,
    bezeichnung,
    ziel,
    spalten,
  });
  leitungMerken(r.id, r.leitung);
  return r.leitung;
}

export function leitungApi(token: string) {
  const kopf = { [LEITUNG_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<LeitungAnsicht>("GET", `/api/schiffe/leitung${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    zeichen: () => anfrage<BingoZeichen[]>("GET", "/api/schiffe/leitung/zeichen", kopf),
    aktion: (a: Aktion) => anfrage<{ ok: boolean }>("POST", "/api/schiffe/leitung/aktion", kopf, a),
    qr: (text: string) => anfrage<{ svg: string }>("POST", "/api/schiffe/leitung/qr", kopf, { text }),
  };
}

/** Schnittstelle der Leitungsseite (die Tour setzt dafuer Beispieldaten ein). */
export type SchiffeLeitungApi = ReturnType<typeof leitungApi>;

export function teamApi(token: string) {
  const kopf = { [TEILNAHME_HEADER]: token };
  return {
    lesen: (stand: number | null, signal?: AbortSignal) =>
      anfrage<TeamAnsicht>("GET", `/api/schiffe/team${stand === null ? "" : `?stand=${stand}`}`, kopf, undefined, signal),
    bilder: () => anfrage<BingoZeichen[]>("GET", "/api/schiffe/team/bilder", kopf),
    beitreten: (name: string, team: Team) =>
      anfrage<{ status: "aktiv" | "uebernahme" }>("POST", "/api/schiffe/beitreten", kopf, { name, team }),
    schiessen: (feld: number) => anfrage<{ ok: boolean }>("POST", "/api/schiffe/team/schiessen", kopf, { feld }),
  };
}

/** Lage eines Feldes wie auf dem Blatt („A4“); wie `lage` im Server. */
export function lage(feld: number, spalten: number): string {
  const s = Math.max(1, spalten);
  return `${spaltenname(feld % s)}${Math.floor(feld / s) + 1}`;
}

/** Spaltenname A, B, … Z, AA, AB … (wie tz-core `spaltenname`). */
export function spaltenname(index: number): string {
  let n = index + 1;
  let name = "";
  while (n > 0) {
    const rest = (n - 1) % 26;
    name = String.fromCharCode(65 + rest) + name;
    n = Math.floor((n - 1) / 26);
  }
  return name;
}

/** Ergebnistext einer beendeten Runde. */
export function endeText(ende: Ende | null, teams: readonly { name: string }[]): string {
  if (!ende) return "Die Runde wurde vorzeitig beendet.";
  if (ende.art === "unentschieden") return "Unentschieden – beide Teams haben gleich viele Treffer.";
  return `${teams[ende.team]?.name ?? "Team"} gewinnt die Runde!`;
}
