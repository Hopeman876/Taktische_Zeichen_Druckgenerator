<script lang="ts">
  // „Projekt speichern…“ in der Web-App: dauerhaft auf dem Server oder als Datei auf das Geraet.
  import { api, fehlerText } from "../lib/api";
  import { jsonSpeichernUnter, PROJEKT_FILTER } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  let name = $state(store.projektName);
  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);

  async function speichern(): Promise<void> {
    const n = name.trim();
    if (!n || arbeitet) return;
    arbeitet = true;
    fehler = null;
    try {
      const vorhanden = (await api.projekteListe()).some((p) => p.name.toLowerCase() === n.toLowerCase());
      if (
        vorhanden &&
        !(await store.bestaetigen("Projekt überschreiben", `„${n}“ gibt es schon. Soll es ersetzt werden?`, "Ersetzen"))
      )
        return;
      const { datei } = await api.projektSpeichern(n, store.session(), vorhanden);
      store.projektName = n;
      store.hinweis(`Projekt gespeichert: ${datei}`);
      schliessen();
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      arbeitet = false;
    }
  }

  async function herunterladen(): Promise<void> {
    await jsonSpeichernUnter(store.session(), `${name.trim() || "Projekt"}.tzdg.json`, PROJEKT_FILTER);
    schliessen();
  }
</script>

<UebersichtDialog titel="Projekt speichern" {schliessen} breite={460}>
  <form
    id="projekt-speichern"
    onsubmit={(e) => {
      e.preventDefault();
      void speichern();
    }}
  >
    <label>
      <span>Name</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="text" bind:value={name} placeholder="z. B. OV Musterstadt" autofocus />
    </label>
  </form>
  <p class="muted">
    Das Projekt steht danach unter „Projekt öffnen…“ und beim Beschriften der Sortierkoffer zur Auswahl, für alle mit
    dem Zugangscode.
  </p>
  {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
  {#snippet knoepfe()}
    <button class="links" onclick={herunterladen}>Als Datei herunterladen</button>
    <button onclick={schliessen}>Abbrechen</button>
    <button class="primary" type="submit" form="projekt-speichern" disabled={!name.trim() || arbeitet}>Speichern</button>
  {/snippet}
</UebersichtDialog>

<style>
  label {
    display: grid;
    gap: 4px;
  }
  input {
    border: 1px solid var(--border);
    background: var(--panel);
    border-radius: var(--radius);
    padding: 7px 9px;
    font-size: 16px;
  }
  p {
    margin: 0;
  }
  .links {
    margin-right: auto;
  }
</style>
