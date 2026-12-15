// Suche in Vorlagen: gemeinsam fuer Hauptfenster und Spiel-Dialog.

import type { VorlageInfo } from "./types";

/** Pause nach dem letzten Tastendruck, bevor gefiltert wird (Eingabe bleibt sofort sichtbar). */
export const SUCHE_VERZOEGERUNG_MS = 250;

/** Kleingeschriebene Namen, einmal pro Vorlage berechnet. */
const suchTexte = new WeakMap<VorlageInfo, string>();

function suchText(v: VorlageInfo): string {
  let t = suchTexte.get(v);
  if (t === undefined) {
    t = v.name.toLowerCase();
    suchTexte.set(v, t);
  }
  return t;
}

/** Vorlagen, deren Name den Suchtext enthaelt (ohne Gross-/Kleinschreibung); leer = alle. */
export function filtereVorlagen(alle: VorlageInfo[], suche: string): VorlageInfo[] {
  const s = suche.trim().toLowerCase();
  return s ? alle.filter((v) => suchText(v).includes(s)) : alle;
}
