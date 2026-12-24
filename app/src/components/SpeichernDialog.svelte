<script lang="ts">
  // Speichern in der Web-App: unter einem Namen dauerhaft auf dem Server oder als Datei auf das Geraet.
  import type { Snippet } from "svelte";
  import { fehlerText } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import type { Gespeichert } from "../lib/types";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let {
    art,
    vorgabe,
    beispiel,
    vorhandene,
    ablegen,
    alsDatei,
    fertig,
    schliessen,
    children,
  }: {
    /** „Projekt“ oder „Übersicht“. */
    art: string;
    /** Bisheriger Name. */
    vorgabe: string;
    beispiel: string;
    vorhandene: () => Promise<Gespeichert[]>;
    ablegen: (name: string, ueberschreiben: boolean) => Promise<Gespeichert>;
    alsDatei: (name: string) => Promise<unknown>;
    fertig: (g: Gespeichert) => void;
    schliessen: () => void;
    /** Erklaerung unter dem Namen. */
    children: Snippet;
  } = $props();

  // svelte-ignore state_referenced_locally
  let name = $state(vorgabe);
  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);

  async function sicher(fn: () => Promise<void>): Promise<void> {
    if (arbeitet) return;
    arbeitet = true;
    fehler = null;
    try {
      await fn();
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      arbeitet = false;
    }
  }

  const speichern = () =>
    sicher(async () => {
      const n = name.trim();
      if (!n) return;
      // Schreibweise der vorhandenen Datei behalten, sonst entstuende eine zweite
      const alt = (await vorhandene()).find((x) => x.name.toLowerCase() === n.toLowerCase());
      if (alt && !(await store.bestaetigen(`${art} überschreiben`, `„${alt.name}“ gibt es schon. Ersetzen?`, "Ersetzen")))
        return;
      const g = await ablegen(alt?.name ?? n, !!alt);
      schliessen();
      fertig(g);
    });

  const herunterladen = () =>
    sicher(async () => {
      await alsDatei(name.trim() || art);
      schliessen();
    });
</script>

<UebersichtDialog titel="{art} speichern" {schliessen} breite={460}>
  <form
    id="speichern"
    onsubmit={(e) => {
      e.preventDefault();
      void speichern();
    }}
  >
    <label>
      <span>Name</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="text" bind:value={name} placeholder={beispiel} autofocus />
    </label>
  </form>
  <p class="muted">{@render children()}</p>
  {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
  {#snippet knoepfe()}
    <button class="links" onclick={herunterladen} disabled={arbeitet}>Als Datei herunterladen</button>
    <button onclick={schliessen}>Abbrechen</button>
    <button class="primary" type="submit" form="speichern" disabled={!name.trim() || arbeitet}>Speichern</button>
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
