// Zustand des Spiel-Dialogs (Memory, Quiz, Bingo). Bleibt erhalten, wenn der Dialog geschlossen und
// wieder geoeffnet wird. Die Fachlogik (Karten, Seiten, Raster) liegt komplett in tz-core.

import type { SpielBereich } from "./tour";
import type { DruckConfig, Kategorie, Spielart, SpielAuftrag, SpielZeichen, VorlageInfo, VorlageRef } from "./types";

/** Vorbelegung bis der Kern den Standard liefert (Memory: 2 volle Seitenbloecke, Quiz: 1 Seite). */
const STANDARD_ANZAHL = 40;

/** Ein gewaehltes Zeichen mit optional korrigiertem Namen (leer = Dateiname). */
export interface GewaehltesZeichen {
  info: VorlageInfo;
  name: string;
}

/** Verhaeltnis der gewaehlten zur angegebenen Anzahl. */
export type AnzahlStatus = "passt" | "zu_wenig" | "zu_viel";

export function anzahlStatus(gewaehlt: number, angegeben: number): AnzahlStatus {
  if (gewaehlt < angegeben) return "zu_wenig";
  return gewaehlt > angegeben ? "zu_viel" : "passt";
}

/** Eindeutiger Schluessel einer Vorlage (jedes Zeichen nur einmal waehlbar). */
export function vorlagenSchluessel(v: VorlageInfo): string {
  return v.vorlage.art === "datei" ? v.vorlage.pfad : `#${v.vorlage.blanko}`;
}

/** Verteilung der Zufallsauswahl auf die gewaehlten Ordner. */
export type Verteilung = "zufaellig" | "gleichmaessig";

/** Mischt eine Kopie der Liste (Fisher-Yates). `zufall` liefert Zahlen in [0, 1). */
export function gemischt<T>(liste: readonly T[], zufall: () => number = Math.random): T[] {
  const a = [...liste];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(zufall() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

/**
 * Zieht bis zu `anzahl` verschiedene Vorlagen aus den Toepfen (je Ordner einer), ohne die
 * `ausgeschlossen`en Schluessel. "zufaellig": alle Toepfe zusammen, grosse Ordner liefern also
 * mehr Zeichen; "gleichmaessig": reihum je eine Vorlage aus jedem Ordner, solange er noch welche hat.
 */
export function zufallsAuswahl(
  toepfe: readonly (readonly VorlageInfo[])[],
  anzahl: number,
  verteilung: Verteilung,
  ausgeschlossen: ReadonlySet<string> = new Set(),
  zufall: () => number = Math.random,
): VorlageInfo[] {
  const gesehen = new Set(ausgeschlossen);
  const ergebnis: VorlageInfo[] = [];
  const nehmen = (v: VorlageInfo): void => {
    const k = vorlagenSchluessel(v);
    if (ergebnis.length < anzahl && !gesehen.has(k)) {
      gesehen.add(k);
      ergebnis.push(v);
    }
  };
  if (verteilung === "zufaellig") {
    gemischt(toepfe.flat(), zufall).forEach(nehmen);
    return ergebnis;
  }
  // Reihenfolge der Ordner ebenfalls mischen, damit bei Rest nicht immer die ersten Ordner gewinnen
  const reihen = gemischt(
    toepfe.filter((t) => t.length > 0).map((t) => gemischt(t, zufall)),
    zufall,
  );
  for (let i = 0; ergebnis.length < anzahl && reihen.some((r) => i < r.length); i++) {
    for (const r of reihen) if (i < r.length) nehmen(r[i]);
  }
  return ergebnis;
}

/** Angaben zu einer Vorlage nur aus ihrem Pfad (Name = Dateiname, Format = Endung). */
export function vorlageAusPfad(vorlage: VorlageRef): VorlageInfo {
  if (vorlage.art !== "datei") return { name: "", format: "blanko", vorlage };
  const datei = vorlage.pfad.split(/[\\/]/).pop() ?? vorlage.pfad;
  const punkt = datei.lastIndexOf(".");
  const endung = punkt > 0 ? datei.slice(punkt + 1).toLowerCase() : "";
  const format: VorlageInfo["format"] = endung === "png" ? "png" : endung === "jpg" || endung === "jpeg" ? "jpg" : "svg";
  return { name: punkt > 0 ? datei.slice(0, punkt) : datei, format, vorlage };
}

class SpielZustand {
  art = $state<Spielart>("memory");
  /** Sichtbarer Reiter im Telefon-Layout (die Tour schaltet ihn um). */
  bereich = $state<SpielBereich>("waehlen");
  anzahl = $state(STANDARD_ANZAHL);
  /** Hat der Benutzer die Anzahl selbst eingegeben? Sonst gilt der Standard der Spielart. */
  anzahlManuell = $state(false);
  auswahl = $state<GewaehltesZeichen[]>([]);
  /** Erhoehungen der Anzahl ohne erneute Rueckfrage (gilt bis zum Neustart der App). */
  automatischErhoehen = $state(false);
  /** Angekreuzte Ordner (Pfade) und Verteilung der Zufallsauswahl. */
  zufallOrdner = $state<string[]>([]);
  zufallVerteilung = $state<Verteilung>("zufaellig");

  /** Schluessel der Auswahl, damit `enthaelt` bei Tausenden Kacheln nicht die Liste durchsucht. */
  schluessel = $derived(new Set(this.auswahl.map((z) => vorlagenSchluessel(z.info))));

  artSetzen(art: Spielart): void {
    this.art = art;
    // Ohne Auswahl gilt wieder der Standard der neuen Spielart
    if (this.auswahl.length === 0) this.anzahlManuell = false;
  }

  enthaelt(v: VorlageInfo): boolean {
    return this.schluessel.has(vorlagenSchluessel(v));
  }

  hinzufuegen(v: VorlageInfo): void {
    if (!this.enthaelt(v)) this.auswahl.push({ info: v, name: "" });
  }

  entfernen(v: VorlageInfo): void {
    const k = vorlagenSchluessel(v);
    this.auswahl = this.auswahl.filter((z) => vorlagenSchluessel(z.info) !== k);
  }

  leeren(): void {
    this.auswahl = [];
  }

  /** Bringt die Auswahl in eine zufaellige Reihenfolge (bestimmt die Plaetze auf den Boegen). */
  mischen(): void {
    this.auswahl = gemischt(this.auswahl);
  }

  /** Verschiebt den Eintrag an Position `von` nach `nach` (Positionen ausserhalb werden begrenzt). */
  verschieben(von: number, nach: number): void {
    const ziel = Math.min(this.auswahl.length - 1, Math.max(0, nach));
    if (von === ziel || von < 0 || von >= this.auswahl.length) return;
    const [z] = this.auswahl.splice(von, 1);
    this.auswahl.splice(ziel, 0, z);
  }

  get status(): AnzahlStatus {
    return anzahlStatus(this.auswahl.length, this.anzahl);
  }

  /**
   * Uebernimmt gespeicherte Zeichen (z. B. ein Zeichen-Set) als neue Auswahl. Die Angaben zur
   * Vorlage kommen aus dem Katalog; fehlt eine dort, wird sie aus dem Pfad gebildet. `ergaenzen`
   * behaelt die bisherige Auswahl. Jede Vorlage zaehlt nur einmal; liefert die Zahl der neuen Zeichen.
   */
  uebernehmen(zeichen: SpielZeichen[], katalog: Kategorie | null, ergaenzen = false): number {
    const bekannt = new Map<string, VorlageInfo>();
    const sammeln = (k: Kategorie): void => {
      for (const v of k.vorlagen) bekannt.set(vorlagenSchluessel(v), v);
      k.unterkategorien.forEach(sammeln);
    };
    if (katalog) sammeln(katalog);
    const gesehen = new Set(ergaenzen ? this.schluessel : []);
    const neu = zeichen.flatMap((z) => {
      const ersatz = vorlageAusPfad(z.vorlage);
      const k = vorlagenSchluessel(ersatz);
      if (gesehen.has(k)) return [];
      gesehen.add(k);
      return [{ info: bekannt.get(k) ?? ersatz, name: z.name ?? "" }];
    });
    this.auswahl = ergaenzen ? [...this.auswahl, ...neu] : neu;
    return neu.length;
  }

  /** Auswahl in der Form, die tz-core erwartet. */
  zeichen(): SpielZeichen[] {
    return this.auswahl.map((z) => ({
      vorlage: $state.snapshot(z.info.vorlage),
      name: z.name.trim() === "" ? null : z.name,
    }));
  }

  auftrag(config: DruckConfig, zielOrdner: string): SpielAuftrag {
    return { art: this.art, zeichen: this.zeichen(), config, ziel_ordner: zielOrdner };
  }
}

export const spiel = new SpielZustand();
