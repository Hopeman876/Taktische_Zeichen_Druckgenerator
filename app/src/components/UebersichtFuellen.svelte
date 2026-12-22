<script lang="ts">
  // Automatisch fuellen: nicht platzierte Zeichen der Reihe nach in die freien Zellen.
  import type { FuellOptionen } from "../lib/uebersicht";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  const ECKEN = [
    { vonOben: true, vonLinks: true, label: "oben links" },
    { vonOben: true, vonLinks: false, label: "oben rechts" },
    { vonOben: false, vonLinks: true, label: "unten links" },
    { vonOben: false, vonLinks: false, label: "unten rechts" },
  ];

  let o = $state<FuellOptionen>({ richtung: "spalten", vonOben: false, vonLinks: true, jeKategorie: true });
  const anzahl = $derived(uebersicht.offeneZeichen.length);
</script>

<UebersichtDialog titel="Automatisch füllen" {schliessen} breite={460}>
  <p class="muted">
    {anzahl} nicht platzierte Zeichen kommen in die freien Zellen dieses Blatts. Vorhandenes bleibt stehen.
  </p>
  <div class="zwei" role="group" aria-label="Reihenfolge">
    {#each [["spalten", "Spalte für Spalte"], ["zeilen", "Zeile für Zeile"]] as const as [id, label] (id)}
      <button class:aktiv={o.richtung === id} aria-pressed={o.richtung === id} onclick={() => (o.richtung = id)}>{label}</button>
    {/each}
  </div>
  <div class="muted">Startecke</div>
  <div class="zwei" role="group" aria-label="Startecke">
    {#each ECKEN as e (e.label)}
      {@const an = o.vonOben === e.vonOben && o.vonLinks === e.vonLinks}
      <button class:aktiv={an} aria-pressed={an} onclick={() => (o = { ...o, vonOben: e.vonOben, vonLinks: e.vonLinks })}>
        {e.label}
      </button>
    {/each}
  </div>
  <label class="haken">
    <input type="checkbox" bind:checked={o.jeKategorie} />
    Je Kategorie eine neue {o.richtung === "spalten" ? "Spalte" : "Zeile"} beginnen
  </label>
  {#snippet knoepfe()}
    <button onclick={schliessen}>Abbrechen</button>
    <button
      class="primary"
      disabled={anzahl === 0}
      onclick={() => {
        uebersicht.automatischFuellen($state.snapshot(o));
        schliessen();
      }}>Füllen</button
    >
  {/snippet}
</UebersichtDialog>

<style>
  p {
    margin: 0;
  }
  .zwei {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .zwei button {
    min-height: 40px;
  }
  .aktiv {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .haken {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>
