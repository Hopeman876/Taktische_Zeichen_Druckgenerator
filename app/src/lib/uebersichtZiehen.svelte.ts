// Ziehen auf dem Uebersichtsblatt: Zeichen aus der Liste, ausgewaehlte Zellen oder ein
// Auswahlrahmen. Die Liste startet, das Blatt meldet sein Raster an und zeigt die Vorschau.

import type { Zelle } from "./types";
import { uebersicht } from "./uebersicht.svelte";
import { passtInsRaster, schluessel, umfassend, zelleBei, zellenVon, type Bereich, type Ort } from "./uebersicht";

/** Ab diesem Weg ist es Ziehen statt Klicken. */
const ZIEHEN_AB_PX = 6;

type Vorgang = { x: number; y: number; laeuft: boolean } & (
  | { art: "liste"; ids: string[]; klick: (e: PointerEvent) => void }
  | { art: "auswahl"; start: Ort; zelle: Zelle | undefined; warGewaehlt: boolean }
  | { art: "rahmen"; start: Ort; dazu: boolean }
);

class Ziehen {
  /** Raster-Element des Blatts. */
  raster: HTMLElement | null = null;
  /** Rahmen, in dem das Blatt gescrollt wird: Ausserhalb gibt es kein Ziel. */
  fenster: HTMLElement | null = null;
  /** Liste, auf der abgelegte Zeichen vom Blatt verschwinden. */
  liste: HTMLElement | null = null;

  /** Bild am Mauszeiger. */
  geist = $state.raw<{ x: number; y: number; id: string | null; text: string } | null>(null);
  /** Hervorgehobene Ziele; `konflikt` = rot. */
  ziele = $state.raw<Bereich[]>([]);
  konflikt = $state(false);
  ueberListe = $state(false);

  #v: Vorgang | null = null;
  #ende: (() => void) | null = null;
  /** Zuletzt angeklickte Zelle fuer „Umschalt + Klick“. */
  #anker: Ort | null = null;

  /** Zieht Zeichen aus der Liste; ohne Bewegung ist es ein Klick. */
  vonListe(e: PointerEvent, ids: string[], klick: (e: PointerEvent) => void): void {
    if (e.button !== 0) return;
    this.#beginne({ art: "liste", ids, klick, x: e.clientX, y: e.clientY, laeuft: false });
  }

  vonBlatt(e: PointerEvent): void {
    if (e.button !== 0) return;
    const start = this.#ort(e);
    if (!start) return;
    const zelle = zelleBei(uebersicht.koffer, ...start);
    const warGewaehlt = uebersicht.auswahl.has(schluessel(...start));
    const dazu = e.ctrlKey || e.metaKey || uebersicht.mehrfach;
    const basis = { x: e.clientX, y: e.clientY, laeuft: false, start };
    // Eine schon gewaehlte Zelle zieht immer die ganze Auswahl, auch mit Strg und „Mehrere wählen“
    const auswahlZiehen = !e.shiftKey && (warGewaehlt ? uebersicht.gewaehlt.length > 0 : !!zelle && !dazu);
    // Mit dem Finger verschiebt nur eine gewaehlte Zelle, sonst scrollt das Blatt
    if (auswahlZiehen) this.#beginne({ ...basis, art: "auswahl", zelle, warGewaehlt }, e.pointerType !== "mouse" && !warGewaehlt);
    else this.#beginne({ ...basis, art: "rahmen", dazu }, e.pointerType !== "mouse");
    if (e.pointerType === "mouse") {
      e.preventDefault();
      this.raster?.focus({ preventScroll: true });
    }
  }

  /** Bricht ein laufendes Ziehen oder Tippen ohne Wirkung ab. */
  abbrechen(): void {
    this.#ende?.();
  }

  #beginne(v: Vorgang, nurTippen = false): void {
    this.#v = v;
    const bewegen = (e: PointerEvent) => {
      if (!nurTippen) this.#bewegen(e);
    };
    const fertig = () => {
      window.removeEventListener("pointermove", bewegen);
      window.removeEventListener("pointerup", los);
      window.removeEventListener("pointercancel", abbruch);
      window.removeEventListener("keydown", taste, true);
      this.#v = null;
      this.#ende = null;
      this.geist = null;
      this.ziele = [];
      this.konflikt = false;
      this.ueberListe = false;
    };
    const los = (e: PointerEvent) => {
      fertig();
      this.#loslassen(v, e);
    };
    const abbruch = () => fertig();
    const taste = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      fertig();
    };
    this.#ende = fertig;
    window.addEventListener("pointermove", bewegen);
    window.addEventListener("pointerup", los);
    window.addEventListener("pointercancel", abbruch);
    window.addEventListener("keydown", taste, true);
  }

  /** Zelle unter dem Zeiger. */
  #ort(e: PointerEvent): Ort | null {
    const [r, f] = [this.raster?.getBoundingClientRect(), this.fenster?.getBoundingClientRect()];
    if (!r || !f || e.clientX < f.left || e.clientX > f.right || e.clientY < f.top || e.clientY > f.bottom) return null;
    const k = uebersicht.koffer;
    const zeile = Math.floor(((e.clientY - r.top) / r.height) * k.zeilen);
    const spalte = Math.floor(((e.clientX - r.left) / r.width) * k.spalten);
    return zeile >= 0 && spalte >= 0 && zeile < k.zeilen && spalte < k.spalten ? [zeile, spalte] : null;
  }

  #aufListe(e: PointerEvent): boolean {
    return !!this.liste?.contains(document.elementFromPoint(e.clientX, e.clientY));
  }

  #bewegen(e: PointerEvent): void {
    const v = this.#v;
    if (!v) return;
    if (!v.laeuft) {
      if (Math.hypot(e.clientX - v.x, e.clientY - v.y) < ZIEHEN_AB_PX) return;
      v.laeuft = true;
      if (v.art === "auswahl" && !v.warGewaehlt && v.zelle) uebersicht.auswaehlen(zellenVon(v.zelle));
    }
    const ort = this.#ort(e);
    if (v.art === "liste") {
      const [id] = v.ids;
      if (v.ids.length > 1) this.#zeigeGeist(e, null, `${v.ids.length} Zeichen`);
      else this.#zeigeGeist(e, id, uebersicht.eintraege.get(id)?.zeichen.name ?? "");
      const z = ort && uebersicht.einsatz(id, ...ort);
      this.ziele = z ? [z.bereich] : [];
      this.konflikt = !!z && z.nachbarn.length > 0;
    } else if (v.art === "auswahl") {
      const g = uebersicht.gewaehlt;
      const einzeln = g.length === 1 ? g[0] : null;
      this.#zeigeGeist(e, einzeln?.zeichen ?? null, einzeln ? uebersicht.nameVon(einzeln) : `${g.length} Zellen`);
      const ziele = ort
        ? g.map((z) => ({ ...z, zeile: z.zeile + ort[0] - v.start[0], spalte: z.spalte + ort[1] - v.start[1] }))
        : [];
      this.ziele = ziele.filter((z) => passtInsRaster(z, uebersicht.koffer));
      this.konflikt = this.ziele.length < ziele.length;
      this.ueberListe = !ort && this.#aufListe(e);
    } else if (ort) this.ziele = [rahmen(v.start, ort)];
  }

  #zeigeGeist(e: PointerEvent, id: string | null, text: string): void {
    this.geist = { x: e.clientX, y: e.clientY, id, text };
  }

  #loslassen(v: Vorgang, e: PointerEvent): void {
    const ort = this.#ort(e);
    if (!v.laeuft) {
      if (Math.hypot(e.clientX - v.x, e.clientY - v.y) < ZIEHEN_AB_PX) this.#klick(v, e);
      return;
    }
    if (v.art === "liste") {
      if (ort) void uebersicht.einsetzen(v.ids, ...ort);
    } else if (v.art === "auswahl") {
      if (ort) uebersicht.verschiebeAuswahl(ort[0] - v.start[0], ort[1] - v.start[1]);
      else if (this.#aufListe(e)) uebersicht.leeren();
    } else {
      const neu = uebersicht.zellenIn(rahmen(v.start, ort ?? v.start));
      uebersicht.auswaehlen(v.dazu ? [...uebersicht.auswahl, ...neu] : neu);
    }
  }

  #klick(v: Vorgang, e: PointerEvent): void {
    if (v.art === "liste") return v.klick(e);
    if (uebersicht.verschieben) return uebersicht.verschiebeNach(...v.start);
    const zellen = uebersicht.zellenAn(...v.start);
    if (e.shiftKey && this.#anker) return uebersicht.auswaehlen(uebersicht.zellenIn(rahmen(this.#anker, v.start)));
    this.#anker = v.start;
    const alt = uebersicht.auswahl;
    const alle = zellen.every((z) => alt.has(z));
    if (e.ctrlKey || e.metaKey || uebersicht.mehrfach)
      uebersicht.auswaehlen(alle ? [...alt].filter((z) => !zellen.includes(z)) : [...alt, ...zellen]);
    else uebersicht.auswaehlen(alle && alt.size === zellen.length ? [] : zellen);
  }

  /** Pfeiltasten bewegen die Auswahl. */
  pfeil(dz: number, ds: number): void {
    const k = uebersicht.koffer;
    const b = uebersicht.auswahlBereich;
    const grenze = (x: number, max: number) => Math.min(max - 1, Math.max(0, x));
    const zeile = b ? (dz > 0 ? b.zeile + b.zeilen : b.zeile + dz) : 0;
    const spalte = b ? (ds > 0 ? b.spalte + b.spalten : b.spalte + ds) : 0;
    const ort: Ort = [grenze(zeile, k.zeilen), grenze(spalte, k.spalten)];
    this.#anker = ort;
    uebersicht.auswaehlen(uebersicht.zellenAn(...ort));
  }
}

function rahmen(a: Ort, b: Ort): Bereich {
  return umfassend([schluessel(...a), schluessel(...b)])!;
}

export const ziehen = new Ziehen();
