<script lang="ts">
  // Zeichen ergaenzen, die in keinem Projekt sind: direkt aus dem Vorlagenordner.
  import { store } from "../lib/store.svelte";
  import { filtereVorlagen } from "../lib/suche";
  import type { Kategorie, VorlageInfo } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import Miniatur from "./Miniatur.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  /** Mehr Treffer auf einmal machen den Dialog langsam, dann hilft die Suche. */
  const MAX_TREFFER = 120;

  interface Eintrag {
    vorlage: VorlageInfo;
    kategorie: string;
  }

  let suche = $state("");
  let ordner = $state("");

  /** Pfade aller Ordner mit Vorlagen, wie sie im Katalog stehen. */
  function sammle(k: Kategorie, oberste = false): Eintrag[] {
    return [
      ...k.vorlagen.map((vorlage) => ({ vorlage, kategorie: oberste ? "" : k.name })),
      ...k.unterkategorien.flatMap((x) => sammle(x)),
    ];
  }
  const alle = $derived(store.katalog ? sammle(store.katalog, true) : []);
  const ordnerListe = $derived([...new Set(alle.map((e) => e.kategorie))].filter(Boolean));
  const treffer = $derived.by(() => {
    const imOrdner = ordner ? alle.filter((e) => e.kategorie === ordner) : alle;
    const passend = new Set(filtereVorlagen(imOrdner.map((e) => e.vorlage), suche));
    return imOrdner.filter((e) => passend.has(e.vorlage));
  });

  const pfad = (v: VorlageInfo): string => (v.vorlage.art === "datei" ? v.vorlage.pfad : "");
  /** Schon aus den Vorlagen ergaenzte Grafiken. */
  const drin = $derived(
    new Set(
      uebersicht.stand.projekte
        .filter((p) => p.herkunft === "vorlagen")
        .flatMap((p) => p.zeichen.map((z) => (z.vorlage.art === "datei" ? z.vorlage.pfad : ""))),
    ),
  );
</script>

{#snippet kopf()}
  <input type="search" placeholder="Vorlage suchen" aria-label="Vorlage suchen" bind:value={suche} />
  <select bind:value={ordner} aria-label="Ordner">
    <option value="">Alle Ordner</option>
    {#each ordnerListe as o (o)}<option value={o}>{o}</option>{/each}
  </select>
{/snippet}

<UebersichtDialog titel="Zeichen aus den Vorlagen" {schliessen} {kopf} voll>
  <p class="muted">Diese Zeichen gehören zu keinem Projekt und kommen zusätzlich in die Liste.</p>
  {#each treffer.slice(0, MAX_TREFFER) as e (pfad(e.vorlage))}
    {@const da = drin.has(pfad(e.vorlage))}
    <div class="eintrag">
      <span class="bild"><Miniatur vorlage={e.vorlage} px={48} /></span>
      <span class="name">{e.vorlage.name}<small class="muted">{e.kategorie}</small></span>
      <button disabled={da} onclick={() => uebersicht.vorlageHinzufuegen(e.vorlage, e.kategorie)}>
        {da ? "In der Liste" : "Hinzufügen"}
      </button>
    </div>
  {:else}
    <p class="muted">Keine Vorlage gefunden.</p>
  {/each}
  {#if treffer.length > MAX_TREFFER}
    <p class="muted">{treffer.length - MAX_TREFFER} weitere Treffer. Grenze die Suche ein.</p>
  {/if}
  {#snippet knoepfe()}
    <button class="primary" onclick={schliessen}>Fertig</button>
  {/snippet}
</UebersichtDialog>

<style>
  input,
  select {
    width: 100%;
    border: 1px solid var(--border);
    background: var(--panel);
    border-radius: var(--radius);
    padding: 5px 8px;
  }
  p {
    margin: 0;
  }
  .eintrag {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .bild {
    width: 48px;
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    font-size: 13px;
  }
  @media (max-width: 760px) {
    input,
    select {
      font-size: 16px;
      min-height: 40px;
    }
    .eintrag button {
      min-height: 40px;
    }
  }
</style>
