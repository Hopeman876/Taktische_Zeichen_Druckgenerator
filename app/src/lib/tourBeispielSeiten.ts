// Beispieldaten fuer die Leitungsseiten von Online-Bingo, Schiffe versenken und Memory in der
// Einfuehrungstour. Die echten Seiten bekommen statt der Server-Schnittstelle eine, die nur diese
// Daten liefert und nichts speichert. So zeigt die Tour jede Stelle dort, wo sie wirklich ist.

import { api } from "./api";
import type {
  BingoLeitungApi,
  BingoZeichen,
  LeitungAnsicht as BingoAnsicht,
  SitzungsUebersicht,
  TeilnehmerZeile,
} from "./bingo";
import { lage, type LeitungAnsicht as SchiffeAnsicht, type SchiffeLeitungApi, type SchussZeile, type Team } from "./schiffe";
import type { LeitungAnsicht as MemoryAnsicht, MemoryLeitungApi } from "./memory";
import { zeichenName } from "./tourBeispiele";
import type { VorlageInfo } from "./types";

/** Ansichten, die die Tour zeigt. */
export type BeispielSeite =
  | "bingo-warten"
  | "bingo-runde"
  | "bingo-meldung"
  | "schiffe-runde"
  | "schiffe-historie"
  | "memory-runde"
  | "sitzungen";

/** Anzahl Zeichen der Beispiele (Bingo 3 × 3 mit Joker, Schiffe versenken 4 × 3). */
const ANZAHL = 12;
/** Groesse der Bilder in px (wie die Zeichen auf den echten Seiten). */
const BILD_PX = 256;
/** Kantenlaenge des Platzhalter-QR-Codes in Modulen und Groesse der Suchmuster. */
const QR_SEITE = 21;
const QR_SUCHMUSTER = 7;
const ID = "tour-beispiel";
const TEILNAHME = "beispiel";
const BINGO_GROESSE = 3;
const MAX_TEILNEHMER = 100;

const SCHIFFE_SPALTEN = 4;
const SCHIFFE_ZEILEN = 3;
const SCHIFFE_ZIEL = 3;

/** Zeichen mit Bildern (Data-URLs), Nummer = Position; wenige Beispiele werden wiederholt. */
export async function beispielZeichen(vorlagen: VorlageInfo[]): Promise<BingoZeichen[]> {
  if (vorlagen.length === 0) return [];
  const liste = Array.from({ length: ANZAHL }, (_, nr) => vorlagen[nr % vorlagen.length]);
  const bilder = await Promise.all(
    liste.map((v) => (v.vorlage.art === "datei" ? api.miniatur(v.vorlage.pfad, BILD_PX).catch(() => "") : "")),
  );
  return liste.map((v, nr) => ({ nr, name: zeichenName(v), bild: bilder[nr] }));
}

/** Platzhalter fuer den QR-Code (kein lesbarer Code): Suchmuster in drei Ecken, Rest gemustert. */
function qrPlatzhalter(): string {
  const rechtecke: string[] = [];
  const fern = QR_SEITE - QR_SUCHMUSTER;
  const nah = (v: number): boolean => v < QR_SUCHMUSTER;
  const inEcke = (x: number, y: number): boolean => (nah(x) && nah(y)) || (x >= fern && nah(y)) || (nah(x) && y >= fern);
  for (let y = 0; y < QR_SEITE; y++) {
    for (let x = 0; x < QR_SEITE; x++) {
      let voll: boolean;
      if (inEcke(x, y)) {
        const ex = x < QR_SUCHMUSTER ? x : x - fern;
        const ey = y < QR_SUCHMUSTER ? y : y - fern;
        const rand = Math.min(ex, ey, QR_SUCHMUSTER - 1 - ex, QR_SUCHMUSTER - 1 - ey);
        voll = rand !== 1;
      } else voll = (x * 7 + y * 13 + x * y) % 5 < 2;
      if (voll) rechtecke.push(`<rect x="${x}" y="${y}" width="1" height="1"/>`);
    }
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-2 -2 ${QR_SEITE + 4} ${QR_SEITE + 4}" shape-rendering="crispEdges"><rect x="-2" y="-2" width="${QR_SEITE + 4}" height="${QR_SEITE + 4}" fill="#fff"/><g fill="#000">${rechtecke.join("")}</g></svg>`;
}

/** Liefert die Ansicht einmal; danach wartet `lesen` wie die Live-Abfrage, bis die Seite schliesst. */
function lesenEinmal<T>(ansicht: T): (stand: number | null, signal?: AbortSignal) => Promise<T> {
  return (stand, signal) =>
    stand === null
      ? Promise.resolve(ansicht)
      : new Promise<T>((_, ablehnen) => signal?.addEventListener("abort", () => ablehnen(new Error("beendet"))));
}

const OK = (): Promise<{ ok: boolean }> => Promise.resolve({ ok: true });
const QR = (): Promise<{ svg: string }> => Promise.resolve({ svg: qrPlatzhalter() });

// Bingo ------------------------------------------------------------------------------------------

/** Karten der Teilnehmer (Zeichen-Nummern, Mitte = Joker). Annas Reihe 2 wird vollstaendig gezogen. */
const KARTEN: { name: string; felder: (number | null)[] }[] = [
  { name: "Anna", felder: [0, 1, 2, 3, null, 5, 6, 7, 8] },
  { name: "Ben", felder: [9, 3, 10, 1, null, 11, 4, 0, 6] },
  { name: "Carla", felder: [5, 8, 11, 2, null, 9, 10, 7, 4] },
];

/** Gezogene Zeichen je Ansicht und was jeder markiert hat (Feld-Indizes). */
const GEZOGEN_RUNDE = [3, 7, 9];
const GEZOGEN_MELDUNG = [3, 7, 9, 1, 5];
const MARKIERT: Record<string, number[]> = { Anna: [3, 4, 5, 7], Ben: [1, 4, 7], Carla: [4, 5] };

function teilnehmer(gezogen: number[] | null): TeilnehmerZeile[] {
  return KARTEN.map((k, i) => {
    const felder = gezogen ? k.felder : [];
    const markierte = gezogen ? MARKIERT[k.name] : [];
    const mitZeichen = felder.flatMap((f, feld) => (f === null ? [] : [{ f, feld }]));
    const treffer = mitZeichen.filter(({ f }) => gezogen?.includes(f)).length;
    const richtig = mitZeichen.filter(({ f, feld }) => gezogen?.includes(f) && markierte.includes(feld)).length;
    const markiert = mitZeichen.filter(({ feld }) => markierte.includes(feld)).length;
    const gewonnen = gezogen !== null && k.name === "Anna" && gezogen.includes(3) && gezogen.includes(5);
    return {
      id: i + 1,
      name: k.name,
      aktiv: true,
      uebernahme: false,
      karte: gezogen !== null,
      treffer,
      felder_anzahl: mitZeichen.length,
      markiert,
      richtig,
      falsch: markiert - richtig,
      gewonnen,
      bingo_markiert: gewonnen,
      felder,
      markierte,
    };
  });
}

function bingoAnsicht(seite: BeispielSeite): BingoAnsicht {
  const gezogen = seite === "bingo-warten" ? null : seite === "bingo-meldung" ? GEZOGEN_MELDUNG : GEZOGEN_RUNDE;
  return {
    stand: 1,
    id: ID,
    modus: "vor_ort",
    bezeichnung: "Ausbildungsabend (Beispiel)",
    teilnahme: TEILNAHME,
    teilnehmer: teilnehmer(gezogen),
    runde: gezogen
      ? {
          nr: 1,
          groesse: BINGO_GROESSE,
          joker: true,
          laeuft: true,
          zeichen: Array.from({ length: ANZAHL }, (_, i) => i),
          gezogen,
        }
      : null,
    meldungen:
      seite === "bingo-meldung"
        ? [{ id: 1, teilnehmer: 1, name: "Anna", nach_ziehung: GEZOGEN_MELDUNG.length, gueltig: true }]
        : [],
    max_teilnehmer: MAX_TEILNEHMER,
    app_url: null,
  };
}

export function bingoBeispiel(seite: BeispielSeite, zeichen: BingoZeichen[]): BingoLeitungApi {
  return { lesen: lesenEinmal(bingoAnsicht(seite)), zeichen: () => Promise.resolve(zeichen), aktion: OK, qr: QR };
}

// Schiffe versenken ------------------------------------------------------------------------------

/** Bisherige Zuege: Team, Feld, Treffer, wer gewaehlt hat. Team 2 hat begonnen. */
const ZUEGE: { team: Team; feld: number; treffer: boolean; von: string }[] = [
  { team: 1, feld: 0, treffer: true, von: "Ben" },
  { team: 0, feld: 2, treffer: false, von: "Anna" },
  { team: 1, feld: 11, treffer: false, von: "David" },
  { team: 0, feld: 8, treffer: true, von: "Carla" },
];
/** Offenes Feld: Team 2 hat B2 gewaehlt, Team 1 soll das Zeichen benennen. */
const OFFEN = { team: 1 as Team, feld: 5, von: "Ben" };

function schuss(id: number, team: Team, feld: number, treffer: boolean | null, von: string, zeichen: BingoZeichen[]): SchussZeile {
  return { id, team, feld, lage: lage(feld, SCHIFFE_SPALTEN), zeichen: feld, treffer, von, name: zeichen[feld]?.name ?? null };
}

function schiffeAnsicht(zeichen: BingoZeichen[]): SchiffeAnsicht {
  const schuesse = ZUEGE.map((z, i) => schuss(i + 1, z.team, z.feld, z.treffer, z.von, zeichen));
  const punkte = (t: Team): number => ZUEGE.filter((z) => z.treffer && z.team === t).length;
  return {
    stand: 1,
    id: ID,
    bezeichnung: "Ausbildungsabend (Beispiel)",
    teilnahme: TEILNAHME,
    teams: [
      { name: "Team 1", siege: 0, mitglieder: [{ id: 1, name: "Anna", uebernahme: false }, { id: 3, name: "Carla", uebernahme: false }] },
      { name: "Team 2", siege: 0, mitglieder: [{ id: 2, name: "Ben", uebernahme: false }, { id: 4, name: "David", uebernahme: false }] },
    ],
    runde: {
      nr: 1,
      spalten: SCHIFFE_SPALTEN,
      zeilen: SCHIFFE_ZEILEN,
      ziel: SCHIFFE_ZIEL,
      felder: Array.from({ length: SCHIFFE_SPALTEN * SCHIFFE_ZEILEN }, (_, i) => i),
      laeuft: true,
      beginner: 1,
      am_zug: OFFEN.team,
      treffer: [punkte(0), punkte(1)],
      ende: null,
      schuesse,
      offen: schuss(ZUEGE.length + 1, OFFEN.team, OFFEN.feld, null, OFFEN.von, zeichen),
    },
    einstellungen: { spalten: SCHIFFE_SPALTEN, zeilen: SCHIFFE_ZEILEN, ziel: SCHIFFE_ZIEL },
    anzahl_zeichen: ANZAHL,
    max_teilnehmer: MAX_TEILNEHMER,
    app_url: null,
  };
}

export function schiffeBeispiel(zeichen: BingoZeichen[]): SchiffeLeitungApi {
  return { lesen: lesenEinmal(schiffeAnsicht(zeichen)), zeichen: () => Promise.resolve(zeichen), aktion: OK, qr: QR };
}

// Memory -----------------------------------------------------------------------------------------

const MEMORY_PAARE = 6;
/** Lage der Karten: Zahl = Zeichen; die erste Karte einer Zahl zeigt das Zeichen, die zweite den Namen. */
const MEMORY_KARTEN = [0, 3, 1, 4, 2, 0, 5, 1, 3, 5, 4, 2];
/** Anna hat das erste Paar gefunden, Ben hat gerade eine Karte aufgedeckt. */
const MEMORY_GEFUNDEN = 0;
const MEMORY_OFFEN = 2;

function memoryAnsicht(): MemoryAnsicht {
  const offen = (i: number): boolean => i === MEMORY_OFFEN || MEMORY_KARTEN[i] === MEMORY_GEFUNDEN;
  return {
    stand: 1,
    id: ID,
    modus: "einzeln",
    bezeichnung: "Ausbildungsabend (Beispiel)",
    teilnahme: TEILNAHME,
    teams: [
      { name: "Team 1", siege: 0, mitglieder: 0 },
      { name: "Team 2", siege: 0, mitglieder: 0 },
    ],
    teilnehmer: ["Anna", "Ben", "Carla"].map((name, i) => ({ id: i + 1, name, team: 0, uebernahme: false, siege: 0 })),
    runde: {
      nr: 1,
      laeuft: true,
      teams: false,
      karten: MEMORY_KARTEN.map((zeichen, i) => ({
        zeichen: offen(i) ? zeichen : null,
        seite: offen(i) ? (MEMORY_KARTEN.indexOf(zeichen) === i ? "zeichen" : "gegenstueck") : null,
        partei: zeichen === MEMORY_GEFUNDEN ? 1 : null,
      })),
      parteien: ["Anna", "Ben", "Carla"].map((name, i) => ({ id: i + 1, name, paare: i === 0 ? 1 : 0, weg: false })),
      am_zug: 2,
      offen: [MEMORY_OFFEN],
      wartet: false,
      gefunden: [{ zeichen: MEMORY_GEFUNDEN, partei: 1, von: "Anna" }],
      zuege: 2,
      fertig: false,
      sieger: [],
    },
    einstellungen: { paare: MEMORY_PAARE, sekunden: 4, bilder: true },
    anzahl_zeichen: ANZAHL,
    anzahl_bilder: 0,
    max_teilnehmer: MAX_TEILNEHMER,
    app_url: null,
  };
}

export function memoryBeispiel(zeichen: BingoZeichen[]): MemoryLeitungApi {
  const motive = zeichen.map((z) => ({ zeichen: z.nr, name: z.name ?? "", bild: z.bild, paarbild: null }));
  return { lesen: lesenEinmal(memoryAnsicht()), motive: () => Promise.resolve(motive), aktion: OK, qr: QR };
}

// Spielsitzungen ---------------------------------------------------------------------------------

const SEKUNDEN_JE_STUNDE = 3600;
const SEKUNDEN_JE_TAG = 24 * SEKUNDEN_JE_STUNDE;
/** Tage bis zum automatischen Loeschen (wie die Voreinstellung des Servers). */
const INAKTIV_TAGE = 7;

/** Beispiel-Uebersicht: eine laufende Bingo- und eine Schiffe-versenken-Sitzung. */
export function sitzungenBeispiel(): SitzungsUebersicht {
  const jetzt = Math.floor(Date.now() / 1000);
  return {
    inaktiv_tage: INAKTIV_TAGE,
    sitzungen: [
      {
        id: "beispiel-bingo",
        spielart: "bingo",
        bezeichnung: "Ausbildungsabend (Beispiel)",
        modus: "vor_ort",
        angelegt: jetzt - 2 * SEKUNDEN_JE_STUNDE,
        aktiv: jetzt - SEKUNDEN_JE_STUNDE / 4,
        teilnehmer: 3,
        runden: 1,
        runde_laeuft: true,
        oeffnen: true,
      },
      {
        id: "beispiel-schiffe",
        spielart: "schiffe",
        bezeichnung: "Gruppenführer-Lehrgang (Beispiel)",
        modus: "",
        angelegt: jetzt - 3 * SEKUNDEN_JE_TAG,
        aktiv: jetzt - 2 * SEKUNDEN_JE_TAG,
        teilnehmer: 4,
        runden: 2,
        runde_laeuft: false,
        oeffnen: true,
      },
    ],
  };
}
