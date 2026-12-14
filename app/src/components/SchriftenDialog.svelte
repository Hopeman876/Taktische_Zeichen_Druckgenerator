<script lang="ts">
  // Schriften-Check: Welche Schriften verwenden die Vorlagen, welche fehlen? Am PC lassen sich
  // die benoetigten Schriftdateien in einen Ordner kopieren (z. B. fuer die NAS), im Browser
  // gibt es den Bericht als Textdatei.
  import { api, fehlerText, istWeb } from "../lib/api";
  import { ordnerWaehlen, textHerunterladen } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import type { SchriftBericht, SchriftStatus } from "../lib/types";

  let { schliessen }: { schliessen: () => void } = $props();

  const STATUS: Record<SchriftStatus, { text: string; klasse: string }> = {
    fehlt: { text: "fehlt", klasse: "fehler" },
    ersetzt: { text: "fehlt – ersetzt", klasse: "warn" },
    vorhanden: { text: "vorhanden", klasse: "ok" },
  };
  const BERICHT_DATEI = "Schriften-Bericht.txt";

  let bericht = $state<SchriftBericht | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(true);
  let exportMeldung = $state<string | null>(null);

  api
    .schriftenBericht(store.vorlagenOrdner)
    .then((b) => (bericht = b))
    .catch((e) => (fehler = fehlerText(e)))
    .finally(() => (laeuft = false));

  async function exportieren(): Promise<void> {
    const ziel = await ordnerWaehlen("Ordner für die benötigten Schriften wählen", store.vorlagenOrdner);
    if (!ziel) return;
    laeuft = true;
    exportMeldung = null;
    try {
      const r = await api.schriftenExportieren(store.vorlagenOrdner, ziel);
      exportMeldung = `${r.dateien} Schriftdatei(en) und ${BERICHT_DATEI} nach ${r.ordner} kopiert.`;
    } catch (e) {
      exportMeldung = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  const fehlend = $derived(bericht?.schriften.filter((s) => s.status !== "vorhanden").length ?? 0);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !store.rueckfrage && schliessen()} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="schriften-titel">
    <header>
      <h3 id="schriften-titel">Schriften prüfen</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>
    <div class="inhalt">
      <p class="muted klein">
        Welche Schriften verwenden die Texte in den Vorlagen, und welche fehlen? Fehlt eine Schrift, sieht das
        Zeichen anders aus.
        {#if istWeb}Fehlende Schriften in den Schriften-Ordner des Servers legen und den Container neu starten.{/if}
      </p>
      {#if laeuft && !bericht}
        <p class="muted">Vorlagen werden geprüft … (bei vielen Vorlagen einige Sekunden)</p>
      {/if}
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if bericht}
        <p class="zusammenfassung" class:alles-da={fehlend === 0}>
          {bericht.vorlagen} Vorlagen geprüft · {bericht.schriften.length}
          {bericht.schriften.length === 1 ? "Schrift" : "Schriften"} verwendet ·
          {fehlend === 0 ? "alle vorhanden ✓" : `${fehlend} fehlen`}
        </p>
        {#if bericht.schriften.length > 0}
          <div class="tabelle">
            {#each bericht.schriften as s (s.familie)}
              <div class="zeile">
                <strong class="familie">{s.familie}</strong>
                <span class="marke {STATUS[s.status].klasse}">{STATUS[s.status].text}</span>
                <span class="muted" title={s.beispiele.join("\n")}>
                  in {s.vorlagen} Vorlage(n), z. B. {s.beispiele.slice(0, 2).join(", ")}
                </span>
                {#if s.ersetzt_durch.length > 0}
                  <span class="muted">stattdessen: {s.ersetzt_durch.join(", ")}</span>
                {/if}
                {#if !istWeb && s.dateien.length > 0}
                  <span class="dateien muted">{s.dateien.join(" · ")}</span>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <p class="muted">Die Vorlagen enthalten keine Texte mit eigener Schrift.</p>
        {/if}
        {#if bericht.nicht_lesbar.length > 0}
          <details>
            <summary>{bericht.nicht_lesbar.length} Vorlage(n) nicht lesbar</summary>
            <ul>{#each bericht.nicht_lesbar as n (n)}<li>{n}</li>{/each}</ul>
          </details>
        {/if}
        {#if !istWeb}
          <p class="hinweis lizenz">
            „Benötigte Schriften exportieren“ kopiert nur die Dateien der vorhandenen Schriften, die die Vorlagen
            verwenden – z. B. als Schriften-Ordner für die NAS. Bitte die Lizenz der jeweiligen Schrift beachten.
          </p>
        {/if}
        {#if exportMeldung}<div class="hinweis">{exportMeldung}</div>{/if}
      {/if}
    </div>
    <footer>
      {#if bericht}
        {#if istWeb}
          <button onclick={() => textHerunterladen(bericht!.text, BERICHT_DATEI)}>Bericht herunterladen</button>
        {:else}
          <button class="primary" onclick={exportieren} disabled={laeuft}>Benötigte Schriften exportieren…</button>
        {/if}
      {/if}
      <span class="spacer"></span>
      <button onclick={schliessen}>Schließen</button>
    </footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 12;
    padding: 12px;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(760px, 100%);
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
    flex-wrap: wrap;
  }
  header {
    border-bottom: 1px solid var(--border);
  }
  footer {
    border-top: 1px solid var(--border);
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
  .inhalt p {
    margin: 0;
  }
  .klein {
    font-size: 12px;
  }
  .zusammenfassung {
    font-weight: 600;
    color: var(--warn);
  }
  .zusammenfassung.alles-da {
    color: var(--ok);
  }
  .tabelle {
    display: flex;
    flex-direction: column;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
    padding: 6px 0;
    border-bottom: 1px solid var(--border);
  }
  .familie {
    min-width: 160px;
  }
  .marke {
    font-size: 12px;
    padding: 1px 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
  }
  .marke.fehler {
    color: var(--danger);
    border-color: var(--danger);
  }
  .marke.warn {
    color: var(--warn);
    background: var(--warn-soft);
  }
  .marke.ok {
    color: var(--ok);
    border-color: var(--ok);
  }
  .dateien {
    flex-basis: 100%;
    font-size: 11px;
    overflow-wrap: anywhere;
  }
  .hinweis {
    white-space: normal;
  }
  .lizenz {
    font-size: 12px;
  }
</style>
