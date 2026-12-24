<script lang="ts">
  // Hinweise des Rechenkerns zu den Druckseiten; viele davon bleiben eingeklappt.
  import type { ExportBericht } from "../lib/types";

  let { hinweise }: { hinweise: ExportBericht["hinweise"] } = $props();

  /** Bis zu so vielen Hinweisen ist die Liste gleich offen. */
  const OFFEN_MAX = 2;
</script>

{#if hinweise.length > 0}
  <details open={hinweise.length <= OFFEN_MAX}>
    <summary>{hinweise.length === 1 ? "1 Hinweis" : `${hinweise.length} Hinweise`}</summary>
    <div>
      {#each hinweise as h, i (i)}<div class="hinweis">{h.zeichen}: {h.hinweis.text}</div>{/each}
    </div>
  </details>
{/if}

<style>
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  details > div {
    display: grid;
    gap: 6px;
    margin-top: 6px;
    max-height: 160px;
    overflow: auto;
  }
</style>
