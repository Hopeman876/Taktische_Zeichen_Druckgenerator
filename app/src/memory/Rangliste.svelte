<script lang="ts">
  // Paare je Partei in Zugreihenfolge; wer dran ist, ist hervorgehoben.
  import { parteiFarbe, type RundeZeile } from "../lib/memory";

  let { runde, ichPartei = null }: { runde: RundeZeile; ichPartei?: number | null } = $props();
</script>

<ul class="rangliste" aria-label="Gefundene Paare">
  {#each runde.parteien as p (p.id)}
    <li
      style:--farbe={parteiFarbe(runde, p.id)}
      class:dran={runde.am_zug === p.id}
      class:weg={p.weg}
      aria-current={runde.am_zug === p.id ? "true" : undefined}
    >
      <span class="name">{p.name}{#if p.id === ichPartei}&nbsp;({runde.teams ? "ihr" : "du"}){/if}</span>
      <strong>{p.paare}</strong>
    </li>
  {/each}
</ul>

<style>
  .rangliste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 10px;
    border: 2px solid var(--border);
    border-left: 6px solid var(--farbe);
    border-radius: 8px;
    background: var(--panel);
    font-size: var(--schrift, 14px);
    max-width: 100%;
  }
  .name {
    overflow-wrap: anywhere;
  }
  /* Zweistellige Zahlen sollen die Zeile nicht umbrechen */
  li strong {
    min-width: 2ch;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .dran {
    border-color: var(--farbe);
    background: color-mix(in srgb, var(--farbe) 16%, var(--panel));
  }
  .weg {
    opacity: 0.5;
    text-decoration: line-through;
  }
</style>
