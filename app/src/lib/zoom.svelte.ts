// Zoom einer Vorschau. Anzeige und Bedienung: `ZoomFenster.svelte`, `ZoomKnoepfe.svelte`.

import { tick } from "svelte";

const ZOOM_MIN = 0.2;
const ZOOM_MAX = 6;
/** Faktor je Klick oder Raste des Mausrads. */
export const ZOOM_SCHRITT = 1.25;

export class Zoom {
  /** Fester Massstab (1 = 100 %); `null` = einpassen. */
  wert = $state<number | null>(null);
  /** Massstab, mit dem der Inhalt gerade ins Fenster passt. */
  passend = $state(1);
  /** Inhalt im Fenster; bestimmt, welche Stelle beim Zoomen stehen bleibt. */
  inhalt: HTMLElement | null = null;
  fenster: HTMLElement | null = null;

  get massstab(): number {
    return this.wert ?? this.passend;
  }

  get kleinster(): boolean {
    return this.massstab <= Math.min(this.passend, 1);
  }

  get groesster(): boolean {
    return this.massstab >= ZOOM_MAX;
  }

  einpassen(): void {
    this.wert = null;
  }

  /** Zoomt um `faktor`; die Stelle unter (`x`, `y`) bleibt stehen, ohne Angabe die Mitte des Fensters. */
  async um(faktor: number, x?: number, y?: number): Promise<void> {
    const [f, i] = [this.fenster, this.inhalt];
    if (!f || !i) return;
    const rahmen = f.getBoundingClientRect();
    const px = x ?? rahmen.left + rahmen.width / 2;
    const py = y ?? rahmen.top + rahmen.height / 2;
    const alt = i.getBoundingClientRect();
    const min = Math.max(ZOOM_MIN, Math.min(this.passend, 1));
    this.wert = Math.min(ZOOM_MAX, Math.max(min, this.massstab * faktor));
    await tick();
    const neu = i.getBoundingClientRect();
    f.scrollLeft += neu.left + ((px - alt.left) / alt.width) * neu.width - px;
    f.scrollTop += neu.top + ((py - alt.top) / alt.height) * neu.height - py;
  }
}
