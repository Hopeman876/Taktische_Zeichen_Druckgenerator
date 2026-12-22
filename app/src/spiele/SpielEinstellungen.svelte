<script lang="ts">
  // Einstellungen des Spiele-Servers: nur, was die Spiele betrifft (Kartengroesse, Seitenrand,
  // Schrift der Namen). Feld, Joker, Spielerkarten und Spalten von Schiffe versenken stehen direkt im Spiel.
  import HilfeMenu from "../components/HilfeMenu.svelte";
  import SchriftenDialog from "../components/SchriftenDialog.svelte";
  import { api, fehlerText } from "../lib/api";
  import { store } from "../lib/store.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  let schriften = $state<string[]>([]);
  let pruefenOffen = $state(false);
  let fehler = $state<string[]>([]);
  let meldung = $state<string | null>(null);
  api
    .schriften()
    .then((s) => (schriften = [...s].sort((a, b) => a.localeCompare(b))))
    .catch((e) => (fehler = [fehlerText(e)]));

  async function geaendert(): Promise<void> {
    meldung = null;
    try {
      fehler = await api.configPruefen($state.snapshot(store.config));
      if (fehler.length === 0) store.speichern();
    } catch (e) {
      fehler = [fehlerText(e)];
    }
  }

  async function standardSetzen(): Promise<void> {
    const w = store.info?.werkseinstellungen;
    if (!w) {
      fehler = ["Die Standardeinstellungen sind nicht verfügbar. Bitte die Seite neu laden."];
      return;
    }
    const ok = await store.bestaetigen(
      "Auf Standardeinstellungen setzen",
      "Kartengröße, Seitenrand, Schrift sowie Feldgröße, Joker, Spielerkarten und Spalten von Schiffe versenken auf die Standardwerte setzen?",
      "Zurücksetzen",
    );
    if (!ok) return;
    store.config.spiel = structuredClone($state.snapshot(w.spiel));
    store.config.text.font_family = w.text.font_family;
    await geaendert();
    if (fehler.length === 0) meldung = "Die Einstellungen der Spiele stehen wieder auf den Standardwerten.";
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !store.rueckfrage && !pruefenOffen && schliessen()} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="einst-titel" data-tour="spiele-einstellungen-dialog">
    <header>
      <h3 id="einst-titel">Einstellungen der Spiele</h3>
      <span class="spacer"></span>
      <HilfeMenu bereiche={["einstellungen"]} />
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>
    <div class="inhalt">
      <label class="zeile">
        <span>Memory: Kartengröße (quadratisch, mm)</span>
        <input type="number" min="10" step="1" bind:value={store.config.spiel.karte_mm} onchange={geaendert} />
      </label>
      <label class="zeile">
        <span>Memory: Seitenrand (mm)</span>
        <input type="number" min="0" step="1" bind:value={store.config.spiel.rand_mm} onchange={geaendert} />
      </label>
      <label class="zeile">
        <span>Schrift der Namen auf Karten</span>
        <select bind:value={store.config.text.font_family} onchange={geaendert}>
          {#if !schriften.includes(store.config.text.font_family)}
            <option value={store.config.text.font_family}>{store.config.text.font_family} (nicht vorhanden)</option>
          {/if}
          {#each schriften as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </label>
      <p class="muted klein">
        Feldgröße, Joker, Spielerkarten und Spalten von Schiffe versenken stellst du direkt im Spiel ein. Schriften für die Vorlagen
        kommen aus dem eingebundenen Schriften-Ordner ({schriften.length} Familien geladen).
      </p>
      {#each fehler as f, i (i)}<div class="hinweis fehler">{f}</div>{/each}
      {#if meldung}<div class="hinweis" role="status">{meldung}</div>{/if}
    </div>
    <footer>
      <button onclick={standardSetzen}>Auf Standardeinstellungen setzen</button>
      <button onclick={() => (pruefenOffen = true)}>Schriften prüfen…</button>
      <span class="spacer"></span>
      <button class="primary" onclick={schliessen}>Fertig</button>
    </footer>
  </div>
</div>

{#if pruefenOffen}
  <SchriftenDialog schliessen={() => (pruefenOffen = false)} />
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 10;
    padding: 12px;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(520px, 100%);
    max-height: calc(100dvh - 24px);
    display: flex;
    flex-direction: column;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
  }
  header {
    border-bottom: 1px solid var(--border);
  }
  footer {
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .inhalt {
    padding: 12px 16px;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .zeile {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(120px, 200px);
    align-items: center;
    gap: 8px;
  }
  .klein {
    font-size: 12px;
    margin: 0;
  }
  .hinweis {
    white-space: normal;
  }
</style>
