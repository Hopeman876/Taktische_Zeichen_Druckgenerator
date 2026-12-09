// Zustand des Spiel-Dialogs (Memory, Quiz). Bleibt erhalten, wenn der Dialog geschlossen und
// wieder geoeffnet wird. Die Fachlogik (Karten, Seiten, Raster) liegt komplett in tz-core.

import type { DruckConfig, Spielart, SpielAuftrag, SpielZeichen, VorlageInfo } from "./types";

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

class SpielZustand {
  art = $state<Spielart>("memory");
  anzahl = $state(STANDARD_ANZAHL);
  /** Hat der Benutzer die Anzahl selbst eingegeben? Sonst gilt der Standard der Spielart. */
  anzahlManuell = $state(false);
  auswahl = $state<GewaehltesZeichen[]>([]);
  /** Erhoehungen der Anzahl ohne erneute Rueckfrage (gilt bis zum Neustart der App). */
  automatischErhoehen = $state(false);

  enthaelt(v: VorlageInfo): boolean {
    const k = vorlagenSchluessel(v);
    return this.auswahl.some((z) => vorlagenSchluessel(z.info) === k);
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

  get status(): AnzahlStatus {
    return anzahlStatus(this.auswahl.length, this.anzahl);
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
