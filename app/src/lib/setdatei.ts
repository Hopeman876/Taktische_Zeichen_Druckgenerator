// Austausch von Zeichen zwischen Druckgenerator (Web und PC) und Spiele-Server: Set-Dateien
// (`*.tzdg-set.json`) lesen und schreiben, Zeichen aus Projektdateien uebernehmen und die Vorlagen im
// eigenen Vorlagenordner wiederfinden.

import { api, type ZeichenSetInhalt } from "./api";
import type { JsonDatei } from "./plattform";
import { store } from "./store.svelte";
import type { Posten, SpielZeichen, VorlageRef } from "./types";

const SET_FORMAT = "tzdg-set";
const SET_VERSION = 1;
export const SET_ENDUNG = ".tzdg-set.json";
const PROJEKT_FORMAT = "tzdg-session";
/** So viele fehlende Vorlagen nennt eine Meldung beim Namen. */
const FEHLENDE_NENNEN = 15;

/** Zeichen in der Set-Datei. */
interface SetZeichenDatei {
  /** Pfad relativ zum Vorlagenordner, mit "/" getrennt. */
  pfad: string;
  /** Name auf der Karte; fehlt er, gilt der Dateiname. */
  name?: string;
  /** Hinterlegtes Memory-Bild (JPEG, Base64). */
  bild?: string;
}

export interface SetDatei {
  format: typeof SET_FORMAT;
  version: number;
  name: string;
  zeichen: SetZeichenDatei[];
}

/** Zeichen aus einer Set- oder Projektdatei. */
export interface GelesenesZeichen {
  vorlage: VorlageRef;
  kategorie: string;
  /** Dateiname der Vorlage ohne Endung. */
  name: string;
  /** Name auf der Karte (nur Sets). */
  karte: string | null;
  bild: string | null;
}

export interface GeleseneDatei {
  art: "set" | "projekt";
  name: string;
  zeichen: GelesenesZeichen[];
}

const istObjekt = (x: unknown): x is Record<string, unknown> => typeof x === "object" && x !== null && !Array.isArray(x);
const textOderNull = (x: unknown): string | null => (typeof x === "string" && x.trim() !== "" ? x : null);

/** Zerlegt einen Pfad in Ordner und Dateinamen ohne Endung. */
function zerlegt(pfad: string): { ordner: string; name: string } {
  const norm = pfad.replace(/\\/g, "/");
  const datei = norm.slice(norm.lastIndexOf("/") + 1);
  const punkt = datei.lastIndexOf(".");
  return { ordner: norm.slice(0, Math.max(0, norm.lastIndexOf("/"))), name: punkt > 0 ? datei.slice(0, punkt) : datei };
}

/** Ist das eine Set-Datei (auch einer neueren Version)? */
export const istSetDatei = (daten: unknown): boolean => istObjekt(daten) && daten.format === SET_FORMAT;

function ausSet(datei: string, daten: Record<string, unknown>): GeleseneDatei {
  if (typeof daten.version !== "number" || daten.version > SET_VERSION)
    throw new Error("Die Datei stammt aus einer neueren Programmversion. Bitte aktualisiere das Programm.");
  const liste = Array.isArray(daten.zeichen) ? daten.zeichen.filter(istObjekt) : [];
  return {
    art: "set",
    name: textOderNull(daten.name) ?? datei.replace(/(\.tzdg-set)?\.json$/i, ""),
    zeichen: liste.flatMap((z) => {
      const pfad = textOderNull(z.pfad);
      if (!pfad) return [];
      const { ordner, name } = zerlegt(pfad);
      return [
        { vorlage: { art: "datei", pfad }, kategorie: ordner, name, karte: textOderNull(z.name), bild: textOderNull(z.bild) },
      ];
    }),
  };
}

/** Nur die Zeichen eines Projekts: Layout, Texte und Kopien entfallen, Blanko-Schilder auch. */
export function zeichenAusPosten(posten: readonly Omit<Posten, "id">[]): GelesenesZeichen[] {
  return posten.flatMap((p) => {
    if (p.vorlage.art !== "datei") return [];
    const { ordner, name } = zerlegt(p.vorlage.pfad);
    const kategorie = p.kategorie ?? ordner.slice(ordner.lastIndexOf("/") + 1);
    return [{ vorlage: p.vorlage, kategorie, name: p.name || name, karte: null, bild: null }];
  });
}

/** Liest eine Set- oder Projektdatei; wirft mit einer Meldung fuer den Benutzer. */
export function zeichenAusDatei(d: JsonDatei): GeleseneDatei {
  if (istObjekt(d.daten) && istSetDatei(d.daten)) return ausSet(d.name, d.daten);
  if (istObjekt(d.daten) && d.daten.format === PROJEKT_FORMAT && Array.isArray(d.daten.posten)) {
    const posten = d.daten.posten.filter((p) => istObjekt(p) && istObjekt(p.vorlage)) as unknown as Omit<Posten, "id">[];
    return { art: "projekt", name: d.name.replace(/(\.tzdg)?\.json$/i, ""), zeichen: zeichenAusPosten(posten) };
  }
  throw new Error("Das ist weder ein Zeichen-Set noch ein Projekt des Druckgenerators.");
}

interface MitVorlage {
  vorlage: VorlageRef;
  kategorie?: string;
  name: string;
}

/**
 * Sucht die Vorlagen im eigenen Vorlagenordner: am gespeicherten Pfad, ueber Kategorie und Name, zuletzt
 * allein ueber den Namen, wenn er eindeutig ist. `alle` hat dieselbe Reihenfolge wie die Eingabe;
 * nicht Gefundenes bleibt darin unveraendert und steht zusaetzlich in `fehlend`.
 */
export async function vorlagenAufloesen<T extends MitVorlage>(
  zeichen: readonly T[],
): Promise<{ alle: T[]; gefunden: T[]; fehlend: T[] }> {
  const pfadVon = (z: T): string | null => (z.vorlage.art === "datei" ? z.vorlage.pfad : null);
  const dateien = zeichen.filter((z) => pfadVon(z) !== null);
  const pfade =
    dateien.length === 0
      ? []
      : await api.vorlagenFinden(
          store.vorlagenOrdner,
          dateien.map((z) => ({ pfad: pfadVon(z) ?? "", kategorie: z.kategorie ?? "", name: z.name })),
        );
  const neu = new Map(dateien.map((z, i) => [z, pfade[i]]));
  const ergebnis = { alle: [] as T[], gefunden: [] as T[], fehlend: [] as T[] };
  for (const z of zeichen) {
    const pfad = neu.get(z);
    if (pfad === null) {
      ergebnis.alle.push(z);
      ergebnis.fehlend.push(z);
      continue;
    }
    // Die Kategorie gehoert zum Fundort (die Datei kann in einem anderen Ordner liegen)
    const vorlage: VorlageRef = pfad === undefined ? z.vorlage : { art: "datei", pfad };
    const fertig = { ...z, vorlage, kategorie: store.kategorieVon(vorlage) };
    ergebnis.alle.push(fertig);
    ergebnis.gefunden.push(fertig);
  }
  return ergebnis;
}

/** Namen fehlender Vorlagen als Liste fuer eine Meldung. */
export function fehlendeListe(fehlend: readonly { name: string; kategorie?: string }[]): string {
  const namen = fehlend.slice(0, FEHLENDE_NENNEN).map((z) => `• ${z.kategorie ? `${z.kategorie}/` : ""}${z.name}`);
  const rest = fehlend.length - namen.length;
  return [...namen, ...(rest > 0 ? [`… und ${rest} weitere`] : [])].join("\n");
}

/** Zeichen fuer Spiele und Sets, jede Vorlage nur einmal. */
export function alsSpielZeichen(zeichen: readonly GelesenesZeichen[]): SpielZeichen[] {
  const gesehen = new Set<string>();
  return zeichen.flatMap((z) => {
    if (z.vorlage.art !== "datei" || gesehen.has(z.vorlage.pfad)) return [];
    gesehen.add(z.vorlage.pfad);
    return [{ vorlage: z.vorlage, name: z.karte }];
  });
}

/**
 * Inhalt der Set-Datei. `bildVon` liefert das Memory-Bild zu einer Vorlage (Base64) oder `null`.
 * Hier fehlende Vorlagen kommen mit, denn auf dem anderen Rechner kann es sie geben.
 */
export async function setDatei(
  inhalt: ZeichenSetInhalt,
  bildVon: (v: VorlageRef) => Promise<string | null>,
): Promise<SetDatei> {
  const zeichen: SetZeichenDatei[] = [];
  for (const z of inhalt.zeichen) {
    if (z.vorlage.art !== "datei") continue;
    const kategorie = store.kategorieVon(z.vorlage);
    const datei = z.vorlage.pfad.split(/[\\/]/).pop() ?? z.vorlage.pfad;
    const bild = await bildVon(z.vorlage);
    zeichen.push({
      pfad: kategorie ? `${kategorie}/${datei}` : datei,
      ...(z.name ? { name: z.name } : {}),
      ...(bild ? { bild } : {}),
    });
  }
  zeichen.push(...inhalt.fehlend.map((pfad) => ({ pfad })));
  return { format: SET_FORMAT, version: SET_VERSION, name: inhalt.name, zeichen };
}

/** Dateiname ohne Zeichen, die Windows nicht erlaubt. */
export const setDateiname = (name: string): string => `${name.replace(/[\\/:*?"<>|]/g, "_")}${SET_ENDUNG}`;
