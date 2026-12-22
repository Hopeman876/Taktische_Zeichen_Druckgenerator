<script lang="ts">
  // Uebersicht exportieren: Blaetter und Beschriftungen als getrennte PDF-Dateien in einem neuen
  // Ordner, dazu die Uebersichtsdatei zum spaeteren Weiterarbeiten.
  import { api, fehlerText, istWeb } from "../lib/api";
  import { exportOeffnen, ordnerWaehlen } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import type { ExportBericht, UebersichtTeil } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";
  import UebersichtHinweise from "./UebersichtHinweise.svelte";
  import UebersichtSeiten from "./UebersichtSeiten.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  const u = $derived(uebersicht.stand);
  const ziel = $derived(store.ausgabeOrdner);
  const fehlend = $derived(uebersicht.fehlendAufBlatt);
  const offen = $derived(uebersicht.offeneZeichen.length);

  let blaetter = $state(true);
  let beschriftungen = $state(true);
  let teil = $state<UebersichtTeil>("blaetter");
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let bericht = $state.raw<ExportBericht | null>(null);

  // Datei koennte seit dem letzten Oeffnen verschoben worden sein
  void uebersicht.pruefen();

  const zu = () => !laeuft && schliessen();

  async function zielWaehlen(): Promise<void> {
    const o = await ordnerWaehlen("Ausgabeordner wählen", ziel);
    if (o && store.einstellungen) {
      store.einstellungen.ausgabe_ordner = o;
      store.speichern();
    }
  }

  async function starten(): Promise<void> {
    laeuft = true;
    fehler = null;
    bericht = null;
    const stand = u;
    try {
      bericht = await api.uebersichtExportieren({
        uebersicht: stand,
        blaetter,
        beschriftungen,
        text_als_pfade: store.config.export.text_als_pfade,
        vorlagen_ordner: store.vorlagenOrdner,
        ziel_ordner: ziel,
      });
      // Der Exportordner der Web-App wird nach einem Tag geloescht, dort zaehlt nur „Übersicht speichern…“
      if (!istWeb && uebersicht.stand === stand) uebersicht.geaendert = false;
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  const dateiname = (pfad: string): string => pfad.split(/[\\/]/).pop() ?? pfad;
</script>

<UebersichtDialog titel="Übersicht exportieren" schliessen={zu} voll breite={620}>
  {#if fehlend.length > 0}
    <div class="hinweis fehler">
      {uebersicht.info.grafik_fehlt} Betroffen: {fehlend.join(", ")}. Auf dem Blatt steht dort dieser Hinweis.
    </div>
  {/if}
  {#if offen > 0}
    <div class="hinweis">{offen} Zeichen {offen === 1 ? "liegt" : "liegen"} noch auf keinem Blatt.</div>
  {/if}
  <label class="haken">
    <input type="checkbox" bind:checked={blaetter} disabled={laeuft} />
    Übersichtsblätter ({u.koffer.length === 1 ? "1 Seite" : `${u.koffer.length} Seiten`})
  </label>
  <label class="haken">
    <input type="checkbox" bind:checked={beschriftungen} disabled={laeuft} />
    Seitliche Beschriftungen ({u.koffer.length * u.beschriftung.anzahl} Stück auf DIN A4)
  </label>
  <div class="muted">
    Jeder Export bekommt einen neuen Ordner mit getrennten PDF-Dateien und der Übersichtsdatei.
    {#if istWeb}Zum späteren Weiterarbeiten sichere sie zusätzlich mit „Übersicht speichern…“.{:else}Damit kannst du
      später weiterarbeiten.{/if}
  </div>
  {#if !istWeb}
    <div class="ziel">
      <span>Ausgabeordner:</span><code title={ziel}>{ziel}</code>
      <button onclick={zielWaehlen} disabled={laeuft}>Ändern…</button>
    </div>
  {/if}

  {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
  {#if bericht}
    <div class="ergebnis" role="status">
      <strong>✓ Export fertig</strong>
      <button class="primary" onclick={() => exportOeffnen(bericht!.ordner)}>
        {istWeb ? "Alles herunterladen (ZIP)" : "Ordner öffnen"}
      </button>
    </div>
    <ul>
      {#each bericht.dateien as d (d)}
        <li><button class="link" onclick={() => exportOeffnen(d)}>{dateiname(d)}</button></li>
      {/each}
    </ul>
    <UebersichtHinweise hinweise={bericht.hinweise} />
  {:else}
    <div class="segment" role="group" aria-label="Vorschau">
      <button class:aktiv={teil === "blaetter"} aria-pressed={teil === "blaetter"} onclick={() => (teil = "blaetter")}>Blätter</button>
      <button class:aktiv={teil === "beschriftungen"} aria-pressed={teil === "beschriftungen"} onclick={() => (teil = "beschriftungen")}>
        Beschriftungen
      </button>
    </div>
    <div class="vorschau">{#key teil}<UebersichtSeiten {teil} />{/key}</div>
  {/if}
  {#snippet knoepfe()}
    <button onclick={zu} disabled={laeuft}>Schließen</button>
    <button class="primary" onclick={starten} disabled={laeuft || (!blaetter && !beschriftungen)}>
      {laeuft ? "Exportiere …" : fehlend.length > 0 ? "Trotzdem exportieren" : bericht ? "Noch einmal exportieren" : "Exportieren"}
    </button>
  {/snippet}
</UebersichtDialog>

<style>
  .haken,
  .ziel,
  .ergebnis {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  code {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
  }
  .ergebnis {
    color: var(--ok);
    justify-content: space-between;
    flex-wrap: wrap;
  }
  ul {
    margin: 0;
    padding-left: 18px;
  }
  li {
    padding: 2px 0;
  }
  .link {
    border: none;
    background: none;
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
    white-space: normal;
    text-align: left;
    overflow-wrap: anywhere;
  }
  .segment {
    display: flex;
  }
  .segment button {
    flex: 1;
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
    margin-right: -1px;
  }
  .segment .aktiv {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .vorschau {
    height: 380px;
    padding: 10px;
    border-radius: var(--radius);
    background: light-dark(#dfe3e8, #0f1216);
  }
</style>
