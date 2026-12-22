<script lang="ts">
  // Zeile unter den Filtern: nicht platzierte Zeichen ausblenden, ausgeblendete zeigen und zurueckholen.
  import { uebersicht } from "../lib/uebersicht.svelte";
  import type { StandFilter } from "../lib/uebersichtListe";

  let { stand = $bindable(), ids, auswahl = [] }: {
    stand: StandFilter;
    /** Zeichen, die Suche und Filter gerade zeigen. */
    ids: string[];
    /** Angetippte Zeichen (Telefon); ohne Auswahl gelten die Knoepfe fuer alle gezeigten. */
    auswahl?: string[];
  } = $props();

  const verborgen = $derived([...uebersicht.eintraege.values()].filter((e) => uebersicht.ausgeblendet(e.zeichen)).length);
  const wahl = $derived(auswahl.length > 0 ? auswahl : ids);
  const offen = $derived(wahl.filter((id) => !uebersicht.platziert(id)));
  const wort = $derived(auswahl.length > 0 ? "Ausgewählte" : "Nicht platzierte");

  $effect(() => {
    if (stand === "ausgeblendet" && verborgen === 0) stand = "alle";
  });
</script>

{#if stand === "ausgeblendet"}
  <div class="zeile">
    <button onclick={() => uebersicht.ausblenden(wahl, false)} disabled={wahl.length === 0}>
      {auswahl.length > 0 ? "Ausgewählte" : "Alle"} einblenden ({wahl.length})
    </button>
    <button onclick={() => (stand = "alle")}>Zurück zur Liste</button>
  </div>
{:else if offen.length > 0 || verborgen > 0}
  <div class="zeile">
    {#if offen.length > 0}
      <button onclick={() => uebersicht.ausblenden(offen, true)}>{wort} ausblenden ({offen.length})</button>
    {/if}
    {#if verborgen > 0}<button onclick={() => (stand = "ausgeblendet")}>{verborgen} ausgeblendet</button>{/if}
  </div>
{/if}

<style>
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button {
    flex: auto;
    padding: 3px 6px;
    font-size: 13px;
  }
  @media (max-width: 760px) {
    button {
      min-height: 40px;
    }
  }
</style>
