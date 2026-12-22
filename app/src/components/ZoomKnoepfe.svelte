<script lang="ts">
  // Zoom einer Vorschau: kleiner, groesser, einpassen.
  import { ZOOM_SCHRITT, type Zoom } from "../lib/zoom.svelte";

  let { zoom }: { zoom: Zoom } = $props();

  const HILFE = "Strg + Mausrad zoomt. Verschieben: mit gedrückter mittlerer Maustaste oder Leertaste ziehen.";
</script>

<div class="zoom" role="group" aria-label="Zoom" title={HILFE}>
  <button onclick={() => void zoom.um(1 / ZOOM_SCHRITT)} disabled={zoom.kleinster} aria-label="Verkleinern">−</button>
  <span>{Math.round(zoom.massstab * 100)} %</span>
  <button onclick={() => void zoom.um(ZOOM_SCHRITT)} disabled={zoom.groesster} aria-label="Vergrößern">+</button>
  <button onclick={() => zoom.einpassen()} disabled={zoom.wert === null}>Einpassen</button>
</div>

<style>
  .zoom {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }
  span {
    min-width: 46px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
</style>
