<script lang="ts">
  // Projekte dieser Uebersicht: ansehen, entfernen, weitere hinzufuegen.
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { gruppenTitel } from "../lib/uebersichtListe";
  import LayoutMarke from "./LayoutMarke.svelte";
  import { fehlerText } from "../lib/api";
  import { vorlagenAufloesen } from "../lib/setdatei";
  import type { UebersichtProjekt } from "../lib/types";
  import ProjektWahl from "./ProjektWahl.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  // Ohne Projekt geht es direkt zur Auswahl
  let waehlen = $state(uebersicht.stand.projekte.length === 0);
  const projekte = $derived(uebersicht.stand.projekte);

  /** Projekte anderer Rechner: Grafiken gleich im eigenen Vorlagenordner suchen. */
  async function hinzufuegen(liste: UebersichtProjekt[]): Promise<void> {
    schliessen();
    try {
      const fertig = await Promise.all(
        liste.map(async (p) => ({ ...p, zeichen: (await vorlagenAufloesen(p.zeichen)).alle })),
      );
      uebersicht.projekteHinzufuegen(fertig);
    } catch (e) {
      uebersicht.melden(`Projekt nicht hinzugefügt: ${fehlerText(e)}`);
    }
  }
</script>

{#if waehlen}
  <ProjektWahl
    titel="Projekt hinzufügen"
    mehrere
    vorhanden={projekte.filter((p) => p.herkunft === "projekt").map((p) => p.name)}
    schliessen={() => (projekte.length > 0 ? (waehlen = false) : schliessen())}
    uebernehmen={(liste) => void hinzufuegen(liste.map((g) => g.projekt))}
  />
{:else}
  <UebersichtDialog titel="Projekte in dieser Übersicht" {schliessen}>
    <p class="muted">
      Jedes Projekt behält seine eigenen Druckeinstellungen. So passen S2- und S1-Schilder in denselben Koffer.
    </p>
    {#each projekte as p (p.id)}
      <div class="projekt">
        <div class="name">
          <LayoutMarke layout={p.config.layout} /> <b>{gruppenTitel(p)}</b>
          <small class="muted">
            {p.zeichen.length} Zeichen, davon {p.zeichen.filter((z) => uebersicht.platziert(z.id)).length} platziert
          </small>
        </div>
        {#if p.herkunft === "projekt"}
          <button onclick={() => uebersicht.projektEntfernen(p.id)} aria-label="{p.name} entfernen">Entfernen</button>
        {/if}
      </div>
    {:else}
      <p>Noch kein Projekt enthalten.</p>
    {/each}
    <p class="muted">Beim Entfernen bleiben platzierte Zeichen auf dem Blatt.</p>
    {#snippet knoepfe()}
      <button class="links" onclick={() => (waehlen = true)}>+ Projekt hinzufügen…</button>
      <button class="primary" onclick={schliessen}>Fertig</button>
    {/snippet}
  </UebersichtDialog>
{/if}

<style>
  p {
    margin: 0;
  }
  .projekt {
    display: flex;
    gap: 10px;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 8px 10px;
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
  .links {
    margin-right: auto;
  }
</style>
