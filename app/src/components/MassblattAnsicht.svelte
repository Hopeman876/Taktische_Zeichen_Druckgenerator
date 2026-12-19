<script lang="ts">
  // Zoombare Ansicht des Maßblatts (erste Seite jedes Exports): Zeichen in Originalgröße mit
  // Schnitt-, Beschnitt- und Sicherheitslinien, Bemaßung und Kontrollmaß.
  import { api, fehlerText } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import type { DruckConfig, MassblattAntwort, ZeichenSpec } from "../lib/types";

  /** Aufloesung des Bildes: hoch genug, dass die kleinen Beschriftungen beim Zoomen lesbar bleiben. */
  const BILD_DPI = 250;
  const ZOOM_MIN = 1;
  const ZOOM_MAX = 6;
  const ZOOM_SCHRITT = 1.25;
  const RAND_PX = 24;

  let { spec, schliessen }: { spec: ZeichenSpec; schliessen: () => void } = $props();

  let antwort = $state<MassblattAntwort | null>(null);
  let fehler = $state<string | null>(null);
  let zoom = $state(ZOOM_MIN);
  let behaelterBreite = $state(0);

  api
    .massblattVorschau($state.snapshot(spec) as ZeichenSpec, $state.snapshot(store.config) as DruckConfig, BILD_DPI)
    .then((a) => (antwort = a))
    .catch((e) => (fehler = fehlerText(e)));

  /** Bildbreite in px: "Einpassen" (Zoom 1) entspricht der Behaelterbreite. */
  const breite = $derived(Math.max(100, behaelterBreite - RAND_PX) * zoom);

  function zoomAendern(faktor: number): void {
    zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, zoom * faktor));
  }

  function rad(e: WheelEvent): void {
    if (!e.ctrlKey) return;
    e.preventDefault();
    zoomAendern(e.deltaY < 0 ? ZOOM_SCHRITT : 1 / ZOOM_SCHRITT);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && schliessen()} />

<div class="ansicht" role="dialog" aria-modal="true" aria-label="Maßblatt" data-tour="massblatt">
  <div class="leiste">
    <strong>Maßblatt (1. Seite jedes Exports)</strong>
    {#if antwort}<span class="muted">{antwort.breite_mm} × {antwort.hoehe_mm} mm</span>{/if}
    <span class="spacer"></span>
    <button onclick={() => zoomAendern(1 / ZOOM_SCHRITT)} disabled={zoom <= ZOOM_MIN} aria-label="Verkleinern">−</button>
    <span class="zoom">{Math.round(zoom * 100)} %</span>
    <button onclick={() => zoomAendern(ZOOM_SCHRITT)} disabled={zoom >= ZOOM_MAX} aria-label="Vergrößern">+</button>
    <button onclick={() => (zoom = ZOOM_MIN)}>Einpassen</button>
    <button class="primary" onclick={schliessen}>Schließen</button>
  </div>
  <div class="behaelter" bind:clientWidth={behaelterBreite} onwheel={rad}>
    {#if fehler}
      <div class="hinweis fehler">{fehler}</div>
    {:else if antwort}
      <img src={antwort.bild} alt="Maßblatt mit Schnitt- und Hilfslinien" style="width: {breite}px" />
    {:else}
      <span class="muted">Maßblatt wird erzeugt …</span>
    {/if}
  </div>
  <p class="muted tipp">Strg + Mausrad oder +/− zum Zoomen. Das Maßblatt zeigt das Zeichen in Originalgröße.</p>
</div>

<style>
  .ansicht {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: var(--panel);
    display: flex;
    flex-direction: column;
  }
  .leiste {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
  }
  .zoom {
    min-width: 48px;
    text-align: center;
  }
  .behaelter {
    flex: 1;
    overflow: auto;
    min-height: 0;
    padding: 12px;
    background: var(--bg, #e8eaed);
  }
  img {
    display: block;
    margin: 0 auto;
    background: #fff;
    box-shadow: var(--shadow);
    max-width: none;
  }
  .tipp {
    margin: 0;
    padding: 6px 16px;
    font-size: 12px;
    border-top: 1px solid var(--border);
  }
</style>
