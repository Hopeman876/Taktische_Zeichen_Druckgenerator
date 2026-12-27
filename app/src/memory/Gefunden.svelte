<script lang="ts">
  // Ausklappbare Liste der gefundenen Paare mit Zeichen, Bild und Name (Nachbesprechung).
  import { parteiFarbe, parteiName, type Motive, type RundeZeile } from "../lib/memory";
  import Kartenbild from "./Kartenbild.svelte";

  let { runde, motive }: { runde: RundeZeile; motive: Motive } = $props();
</script>

<details class="gefunden">
  <summary>Gefundene Paare ({runde.gefunden.length} von {runde.karten.length / 2})</summary>
  {#if runde.gefunden.length === 0}
    <p class="muted">Noch kein Paar gefunden.</p>
  {:else}
    <ul>
      {#each runde.gefunden as f (f.zeichen)}
        {@const motiv = motive[f.zeichen]}
        <li style:--farbe={parteiFarbe(runde, f.partei)}>
          <span class="mini"><Kartenbild {motiv} seite="zeichen" /></span>
          {#if motiv?.paarbild}<span class="mini"><Kartenbild {motiv} seite="gegenstueck" /></span>{/if}
          <span class="text">
            <strong>{motiv?.name ?? ""}</strong>
            <span class="muted">
              {parteiName(runde, f.partei)}{#if runde.teams} (von {f.von ?? "Spielleitung"}){/if}
            </span>
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</details>

<style>
  .gefunden {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px 12px;
  }
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  ul {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(280px, 100%), 1fr));
    gap: 8px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    border-left: 5px solid var(--farbe);
    padding-left: 8px;
    min-width: 0;
  }
  .mini {
    container-type: inline-size;
    position: relative;
    flex: none;
    width: 60px;
    aspect-ratio: 1;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
