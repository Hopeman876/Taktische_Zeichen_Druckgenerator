<script lang="ts">
  // Druckoptionen direkt im Spiel (nur Spiele-Server): Kartengroesse und Seitenrand fuer Memory,
  // Schrift der Namen und Zuruecksetzen auf die Standardwerte des geoeffneten Spiels.
  import { api, fehlerText } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import type { DruckConfig, Spielart } from "../lib/types";

  let { art, gesperrt = false }: { art: Spielart; gesperrt?: boolean } = $props();

  /** Grenzen in mm (der Kern prueft sie ebenfalls). */
  const KARTE_MM = { min: 20, max: 190 };
  const RAND_MM = { min: 5, max: 40 };

  /** Werte, die „Standardwerte“ je Spiel zuruecksetzt (die Schrift gilt fuer alle Spiele). */
  const FELDER: Record<Spielart, (keyof DruckConfig["spiel"])[]> = {
    memory: ["karte_mm", "rand_mm"],
    quiz: ["quiz_spalten"],
    bingo: ["bingo_feld", "bingo_joker", "bingo_karten", "bingo_startwert"],
  };
  const FRAGE: Record<Spielart, string> = {
    memory: "Kartengröße, Seitenrand und Schrift auf die Standardwerte setzen?",
    quiz: "Spalten und Schrift auf die Standardwerte setzen?",
    bingo: "Feldgröße, Joker, Spielerkarten, Startwert und Schrift auf die Standardwerte setzen?",
  };

  let schriften = $state<string[]>([]);
  let fehler = $state<string[]>([]);
  api
    .schriften()
    .then((s) => (schriften = [...s].sort((a, b) => a.localeCompare(b))))
    .catch((e) => (fehler = [fehlerText(e)]));

  async function geaendert(): Promise<void> {
    try {
      fehler = await api.configPruefen($state.snapshot(store.config) as DruckConfig);
      if (fehler.length === 0) store.speichern();
    } catch (e) {
      fehler = [fehlerText(e)];
    }
  }

  async function standardSetzen(): Promise<void> {
    const w = store.info?.werkseinstellungen;
    if (!w || !(await store.bestaetigen("Standardwerte", FRAGE[art], "Zurücksetzen"))) return;
    const werte = Object.fromEntries(FELDER[art].map((f) => [f, w.spiel[f]]));
    Object.assign(store.config.spiel, werte);
    store.config.text.font_family = w.text.font_family;
    await geaendert();
  }
</script>

{#if art === "memory"}
  <label title="Kantenlänge der quadratischen Karten">
    <span>Kartengröße (mm)</span>
    <input type="number" min={KARTE_MM.min} max={KARTE_MM.max} step="1" bind:value={store.config.spiel.karte_mm} onchange={geaendert} disabled={gesperrt} />
  </label>
  <label title="Rand der Druckbögen">
    <span>Seitenrand (mm)</span>
    <input type="number" min={RAND_MM.min} max={RAND_MM.max} step="1" bind:value={store.config.spiel.rand_mm} onchange={geaendert} disabled={gesperrt} />
  </label>
{/if}
<label title="Schrift der Namen auf den Druckbögen">
  <span>Schrift</span>
  <select bind:value={store.config.text.font_family} onchange={geaendert} disabled={gesperrt}>
    {#if !schriften.includes(store.config.text.font_family)}
      <option value={store.config.text.font_family}>{store.config.text.font_family} (nicht vorhanden)</option>
    {/if}
    {#each schriften as s (s)}<option value={s}>{s}</option>{/each}
  </select>
</label>
<button onclick={standardSetzen} disabled={gesperrt} title="Werte dieses Spiels zurücksetzen">Standardwerte</button>
{#each fehler as f, i (i)}<div class="hinweis fehler">{f}</div>{/each}

<style>
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  input {
    width: 72px;
  }
  select {
    max-width: 180px;
  }
  .hinweis {
    flex-basis: 100%;
    white-space: normal;
  }
</style>
