// Text auf dem Uebersichtsblatt so weit verkleinern, bis er in sein Feld passt (wie im Druck).

import type { Action } from "svelte/action";

/** Kleinste Schrift und Schrittweite in pt (wie in tz_core). */
const MIN_PT = 4;
const SCHRITT_PT = 0.5;
/** Rundungsfehler der Layoutmasse in px. */
const TOLERANZ_PX = 1;

export interface Einpassen {
  pt: number;
  text: string;
  /** Alles, was sonst die Groesse beeinflusst: Aenderungen loesen neues Messen aus. */
  stand: unknown;
}

/** Setzt die Schriftgroesse; das Element braucht genau ein Kind und eine begrenzte Hoehe. */
export const einpassen: Action<HTMLElement, Einpassen> = (el, start) => {
  const messen = ({ pt }: Einpassen): void => {
    const kind = el.firstElementChild as HTMLElement;
    const passt = () =>
      kind.offsetHeight <= el.clientHeight + TOLERANZ_PX && kind.offsetWidth <= el.clientWidth + TOLERANZ_PX;
    for (let g = pt; ; g -= SCHRITT_PT) {
      el.style.fontSize = `${Math.max(g, MIN_PT)}pt`;
      if (g <= MIN_PT || passt()) return;
    }
  };
  messen(start);
  void document.fonts.ready.then(() => el.isConnected && messen(start));
  return {
    update: (neu) => {
      start = neu;
      messen(neu);
    },
  };
};
