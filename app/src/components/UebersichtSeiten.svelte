<script lang="ts">
  // Genaue Vorschau der Druckseiten (vom Rechenkern gezeichnet) mit Blaettern.
  import { untrack } from "svelte";
  import { api, fehlerText } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import type { UebersichtTeil, UebersichtVorschau } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { Zoom } from "../lib/zoom.svelte";
  import UebersichtHinweise from "./UebersichtHinweise.svelte";
  import ZoomFenster from "./ZoomFenster.svelte";
  import ZoomKnoepfe from "./ZoomKnoepfe.svelte";

  let { teil }: { teil: UebersichtTeil } = $props();

  /** Beim Tippen nicht jede Zwischenstufe zeichnen. */
  const VERZOEGERUNG_MS = 300;
  /** Aufloesung normal und vergroessert, damit die Seite scharf bleibt. */
  const DPI = 110;
  const DPI_GROSS = 250;
  /** Ab diesem Massstab lohnt die feinere Aufloesung. */
  const GROSS_AB = 1.2;
  /** CSS-Pixel je mm. */
  const MM = 96 / 25.4;
  const zoom = new Zoom();
  const dpi = $derived(zoom.massstab > GROSS_AB ? DPI_GROSS : DPI);

  let seite = $state(0);
  let vorschau = $state.raw<UebersichtVorschau | null>(null);
  let fehler = $state<string | null>(null);
  let laedt = $state(false);

  $effect(() => {
    const u = uebersicht.stand;
    const [t, s, d] = [teil, seite, dpi];
    let aktuell = true;
    laedt = true;
    const timer = setTimeout(
      async () => {
        try {
          const v = await api.uebersichtVorschau(u, store.vorlagenOrdner, t, s, d);
          if (!aktuell) return;
          vorschau = v;
          fehler = null;
          // Nach dem Verkleinern kann es weniger Seiten geben
          if (s >= v.seiten) seite = Math.max(0, v.seiten - 1);
        } catch (e) {
          if (aktuell) fehler = fehlerText(e);
        } finally {
          if (aktuell) laedt = false;
        }
      },
      untrack(() => vorschau) ? VERZOEGERUNG_MS : 0,
    );
    return () => {
      aktuell = false;
      clearTimeout(timer);
    };
  });
</script>

<div class="seiten">
  {#if fehler}
    <div class="hinweis fehler">{fehler}</div>
  {:else if vorschau}
    <div class="blaettern">
      <button onclick={() => seite--} disabled={seite === 0} aria-label="Vorherige Seite">‹</button>
      <span>Seite {seite + 1} von {vorschau.seiten}</span>
      <button onclick={() => seite++} disabled={seite >= vorschau.seiten - 1} aria-label="Nächste Seite">›</button>
      <span class="muted">{vorschau.breite_mm} × {vorschau.hoehe_mm} mm</span>
      <ZoomKnoepfe {zoom} />
    </div>
    <ZoomFenster {zoom} breite={vorschau.breite_mm * MM} hoehe={vorschau.hoehe_mm * MM} rand={12}>
      <img class:laedt src={vorschau.bild} alt="Druckseite {seite + 1}" draggable="false" />
    </ZoomFenster>
    <UebersichtHinweise hinweise={vorschau.hinweise} />
  {:else}
    <p class="muted">Lade …</p>
  {/if}
</div>

<style>
  .seiten {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 0;
    height: 100%;
  }
  .blaettern {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
  }
  .laedt {
    opacity: 0.7;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    background: #fff;
    box-shadow: var(--shadow);
  }
</style>
