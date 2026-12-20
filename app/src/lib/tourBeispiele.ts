// Beispielzeichen fuer die Einfuehrungstour: Zeichen aus dem Vorlagenordner, sonst generische
// Formen vom Kern (`beispiel_zeichen`). So zeigt die Tour Auswahl, Vorschau und Spielfelder mit Inhalt.

import { api } from "./api";
import type { Kategorie, VorlageInfo } from "./types";

/** So viele Zeichen legt die Tour in die Auswahl (reicht fuer eine 3 × 3-Bingokarte und Memory). */
export const TOUR_ZEICHEN_ANZAHL = 12;

/** Datei-Vorlagen je Kategorie (Unterkategorien eigene Listen), leere Listen weggelassen. */
function vorlagenJeKategorie(k: Kategorie): VorlageInfo[][] {
  const eigene = k.vorlagen.filter((v) => v.vorlage.art === "datei");
  return [...(eigene.length > 0 ? [eigene] : []), ...k.unterkategorien.flatMap(vorlagenJeKategorie)];
}

/**
 * Bis zu `anzahl` Zeichen aus dem Katalog, reihum aus den Kategorien (damit die Beispiele
 * abwechslungsreich sind). Immer dieselben, damit die Tour bei jedem Start gleich aussieht.
 */
export function beispieleAusKatalog(katalog: Kategorie | null, anzahl = TOUR_ZEICHEN_ANZAHL): VorlageInfo[] {
  if (!katalog) return [];
  const reihen = vorlagenJeKategorie(katalog);
  const ergebnis: VorlageInfo[] = [];
  for (let i = 0; ergebnis.length < anzahl && reihen.some((r) => i < r.length); i++) {
    for (const r of reihen) if (i < r.length && ergebnis.length < anzahl) ergebnis.push(r[i]);
  }
  return ergebnis;
}

/** Beispiele aus dem Vorlagenordner oder, wenn er leer ist, die generischen Zeichen. */
export async function tourBeispiele(katalog: Kategorie | null): Promise<VorlageInfo[]> {
  const ausKatalog = beispieleAusKatalog(katalog);
  if (ausKatalog.length > 0) return ausKatalog;
  try {
    return await api.beispielZeichen();
  } catch {
    // Ohne Beispiele laeuft die Tour wie bisher weiter
    return [];
  }
}

/** Anzeigename eines Zeichens (Dateiname mit Leerzeichen statt Unterstrichen). */
export function zeichenName(v: VorlageInfo): string {
  return v.name.replace(/_/g, " ");
}
