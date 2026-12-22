<script lang="ts">
  import { onDestroy } from "svelte";
  import HilfeMenu from "./HilfeMenu.svelte";
  import MassblattAnsicht from "./MassblattAnsicht.svelte";
  import { api, fehlerText, istWeb } from "../lib/api";
  import { exportOeffnen, ordnerWaehlen } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import type {
    BogenLayout,
    DruckConfig,
    ExportAuftrag,
    ExportBericht,
    ExportFormat,
    Fortschritt,
    SchriftProblem,
    VorlageRef,
  } from "../lib/types";

  let { schliessen }: { schliessen: () => void } = $props();

  /** Dateiendung der automatisch gespeicherten Session (wie beim manuellen Speichern). */
  const SESSION_ENDUNG = ".tzdg.json";

  const FORMATE: { id: ExportFormat; label: string; info: string }[] = [
    { id: "pdf_einzel", label: "PDF – Einzelzeichen", info: "Eine Seite pro Zeichen mit Beschnittzugabe (für Druckereien)." },
    { id: "pdf_bogen", label: "PDF – Schnittbogen", info: "Zeichen in Endgröße im Raster auf DIN A4 (zum Selbstdrucken)." },
    { id: "png", label: "PNG – Einzeldateien", info: "Rasterbild pro Zeichen in der eingestellten Auflösung." },
  ];

  /** Auswahl nur beim PNG-Format; `weiss` entspricht `export.png_hintergrund_weiss`. */
  const PNG_HINTERGRUENDE: { weiss: boolean; label: string; info: string }[] = [
    { weiss: false, label: "Transparent", info: "Zum Weiterverwenden, z.B. in Dokumenten oder Karten." },
    { weiss: true, label: "Weiß", info: "Wenn ein Programm oder Druckdienst transparente Bereiche falsch (z.B. schwarz) darstellt." },
  ];

  let format = $state<ExportFormat>(store.einstellungen?.export_format ?? "pdf_einzel");
  let schnittlinien = $state(store.config.export.schnittlinien);
  let pngWeiss = $state(store.config.export.png_hintergrund_weiss);
  let aufteilen = $state(false);
  let proDatei = $state(100);
  let laeuft = $state(false);
  let fortschritt = $state<Fortschritt | null>(null);
  let bericht = $state<ExportBericht | null>(null);
  let fehler = $state<string | null>(null);
  let bogen = $state<BogenLayout | null>(null);
  let bogenFehler = $state<string | null>(null);
  let massblattOffen = $state(false);
  /** Pfad der automatisch gespeicherten Session-Datei (leer, wenn das Speichern fehlschlug). */
  let sessionDatei = $state<string | null>(null);
  let sessionFehler = $state<string | null>(null);

  const ziel = $derived(store.ausgabeOrdner);

  // Vorab-Pruefung: fehlende Schriften in Vorlagen
  let schriftProbleme = $state<SchriftProblem[]>([]);
  // Frische Pruefung beim Oeffnen: nicht lesbare Vorlagen blockieren den Export
  let geprueft = $state(false);
  store.pruefen().finally(() => (geprueft = true));
  const blockiert = $derived(store.fehlerhafte);
  api
    .schriftenPruefen(store.posten.map((p) => $state.snapshot(p.vorlage) as VorlageRef))
    .then((p) => (schriftProbleme = p))
    .catch(() => {});

  $effect(() => {
    if (format !== "pdf_bogen") return;
    api
      .bogenLayout($state.snapshot(store.config) as DruckConfig)
      .then((b) => ((bogen = b), (bogenFehler = null)))
      .catch((e) => ((bogen = null), (bogenFehler = fehlerText(e))));
  });

  let abmelden: (() => void) | null = null;
  api.aufFortschritt((f) => (fortschritt = f)).then((u) => (abmelden = u));
  onDestroy(() => abmelden?.());

  async function zielWaehlen(): Promise<void> {
    const o = await ordnerWaehlen("Ausgabeordner wählen", ziel);
    if (o && store.einstellungen) {
      store.einstellungen.ausgabe_ordner = o;
      store.speichern();
    }
  }

  async function starten(): Promise<void> {
    if (!store.einstellungen) return;
    store.einstellungen.export_format = format;
    if (format === "png") store.config.export.png_hintergrund_weiss = pngWeiss;
    store.speichern();
    const auftrag: ExportAuftrag = {
      // Reihenfolge wie in der Auftragsliste angezeigt (nach Kategorien gruppiert)
      posten: store.postenSortiert.map((p) => ({
        vorlage: $state.snapshot(p.vorlage),
        modus: p.modus,
        text: p.text,
        grafik_position: p.grafik_position,
        grafik_max_mm: $state.snapshot(p.grafik_max_mm),
        drei_zeilen: p.drei_zeilen ?? false,
        kopien: Math.max(1, Math.round(p.kopien || 1)),
      })),
      config: $state.snapshot(store.config) as DruckConfig,
      format,
      ziel_ordner: ziel,
      schnittlinien,
      zeichen_pro_datei: aufteilen && format !== "png" ? proDatei : null,
    };
    laeuft = true;
    fehler = null;
    bericht = null;
    fortschritt = null;
    sessionDatei = null;
    sessionFehler = null;
    try {
      bericht = await api.exportieren(auftrag);
      await sessionSpeichern(bericht.ordner);
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  /** Legt den Arbeitsstand als JSON im Ausgabeordner ab (wie in der Python-Version). */
  async function sessionSpeichern(ordner: string): Promise<void> {
    const ordnername = ordner.split(/[\\/]/).filter(Boolean).pop() ?? "Export";
    const pfad = `${ordner}${ordner.includes("\\") ? "\\" : "/"}${ordnername}${SESSION_ENDUNG}`;
    try {
      await api.jsonSpeichern(pfad, store.session());
      sessionDatei = pfad;
      // Web-App: Exporte werden nach einiger Zeit geloescht, das Projekt bleibt in der Liste
      if (istWeb) {
        store.projektName ||= ordnername;
        await api.projektSpeichern(store.projektName, store.session(), false);
      }
    } catch (e) {
      sessionFehler = fehlerText(e);
    }
  }

  function zu(): void {
    if (!laeuft) schliessen();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !store.rueckfrage && !massblattOffen && zu()} />

{#if massblattOffen && store.postenSortiert.length > 0}
  {@const erster = store.postenSortiert[0]}
  <MassblattAnsicht
    spec={{
      vorlage: $state.snapshot(erster.vorlage),
      modus: erster.modus,
      text: erster.text,
      grafik_position: erster.grafik_position,
      grafik_max_mm: $state.snapshot(erster.grafik_max_mm),
      drei_zeilen: erster.drei_zeilen ?? false,
    }}
    schliessen={() => (massblattOffen = false)}
  />
{/if}

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && zu()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="export-titel" data-tour="export-dialog">
    <header>
      <h3 id="export-titel">Exportieren</h3>
      <span class="muted">{store.anzahlZeichen} Zeichen</span>
      <span class="spacer"></span>
      {#if !laeuft}<HilfeMenu bereiche={["export"]} />{/if}
      <button class="ghost" onclick={zu} disabled={laeuft} aria-label="Schließen">✕</button>
    </header>
    <div class="inhalt">
      <div class="formate">
        {#each FORMATE as f (f.id)}
          <label class="format" class:aktiv={format === f.id}>
            <input type="radio" name="format" value={f.id} bind:group={format} disabled={laeuft} />
            <span><strong>{f.label}</strong><br /><span class="muted">{f.info}</span></span>
          </label>
        {/each}
      </div>

      {#if format === "png"}
        <fieldset class="hintergrund" disabled={laeuft}>
          <legend>Hintergrund der PNG-Dateien</legend>
          {#each PNG_HINTERGRUENDE as h (h.weiss)}
            <label class="format" class:aktiv={pngWeiss === h.weiss}>
              <input type="radio" name="png-hintergrund" value={h.weiss} bind:group={pngWeiss} />
              <span><strong>{h.label}</strong><br /><span class="muted">{h.info}</span></span>
            </label>
          {/each}
        </fieldset>
      {/if}

      {#if blockiert.length > 0}
        <div class="hinweis fehler">
          <strong>Export nicht möglich:</strong> {blockiert.length} Vorlage(n) sind nicht lesbar. Die Zeilen sind im
          Projekt rot markiert – bitte entfernen oder die Vorlage reparieren.
          <ul>
            {#each blockiert as p (p.id)}
              <li>{p.name}: {store.pruefung[p.id]?.fehler}</li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if schriftProbleme.length > 0}
        <div class="hinweis">
          <strong>Fehlende Schriften in Vorlagen</strong> – diese werden beim Export durch eine Ersatzschrift
          ersetzt. Schrift installieren oder in den Ordner <code>fonts</code> neben der EXE legen.
          <ul>
            {#each schriftProbleme as p (p.pfad)}
              <li>{p.vorlage}: {p.schriften.join(", ")}</li>
            {/each}
          </ul>
        </div>
      {/if}

      <p class="muted">
        Erste {format === "png" ? "Datei" : "Seite"} jedes Exports ist das <strong>Maßblatt</strong>: das Zeichen in
        Originalgröße mit Schnitt- und Hilfslinien und allen Maßen (zur Abstimmung mit der Druckerei).
        {#if store.postenSortiert.length > 0}
          <button class="link" onclick={() => (massblattOffen = true)}>Ansehen</button>
        {/if}
      </p>

      {#if format === "pdf_bogen"}
        {#if bogen}
          <p class="muted">
            {bogen.spalten} × {bogen.zeilen} = {bogen.spalten * bogen.zeilen} Zeichen pro Seite ({bogen.querformat ? "Querformat" : "Hochformat"}),
            {Math.ceil(store.anzahlZeichen / (bogen.spalten * bogen.zeilen))} Seite(n)
          </p>
        {:else if bogenFehler}
          <div class="hinweis fehler">{bogenFehler}</div>
        {/if}
      {/if}

      <label class="feld"><span>Schnittlinien einzeichnen</span><input type="checkbox" bind:checked={schnittlinien} disabled={laeuft} /></label>
      {#if format !== "png"}
        <label class="feld"><span>Auf mehrere PDF-Dateien aufteilen</span><input type="checkbox" bind:checked={aufteilen} disabled={laeuft} /></label>
        {#if aufteilen}
          <label class="feld"><span>Zeichen pro Datei</span><input type="number" min="1" bind:value={proDatei} disabled={laeuft} /></label>
        {/if}
      {/if}
      {#if istWeb}
        <div class="muted">Das Ergebnis wird nach dem Export zum Herunterladen angeboten (24 Stunden lang).</div>
      {:else}
        <div class="ziel">
          <span class="muted">Ziel:</span>
          <code title={ziel}>{ziel}</code>
          <button onclick={zielWaehlen} disabled={laeuft}>Ändern…</button>
        </div>
      {/if}

      {#if laeuft}
        <div class="fortschritt">
          <progress max={fortschritt?.gesamt ?? 1} value={fortschritt?.fertig ?? 0}></progress>
          <span class="muted">{fortschritt?.schritt ?? "Starte …"}</span>
        </div>
      {/if}
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if bericht}
        <div class="ergebnis">
          <strong>Fertig:</strong> {bericht.anzahl_zeichen} Zeichen, {bericht.anzahl_seiten}
          {format === "png" ? "Datei(en)" : bericht.anzahl_seiten === 1 ? "Seite" : "Seiten"} in
          {(bericht.dauer_ms / 1000).toFixed(1)} s
          <button onclick={() => exportOeffnen(bericht!.ordner)}>{istWeb ? "Herunterladen (ZIP)" : "Ordner öffnen"}</button>
        </div>
        {#if sessionDatei}
          <div class="muted">
            Projekt gespeichert:
            <button class="link" onclick={() => exportOeffnen(sessionDatei!)}>{sessionDatei.split(/[\\/]/).pop()}</button>
            (zum späteren Wiederöffnen mit „Projekt öffnen…“)
          </div>
        {/if}
        {#if sessionFehler}
          <div class="hinweis fehler">Projekt konnte nicht gespeichert werden: {sessionFehler}</div>
        {/if}
        {#if bericht.hinweise.length > 0}
          <details open={bericht.hinweise.length <= 5}>
            <summary>
              {bericht.hinweise.length} Hinweis(e)
              {#if bericht.bericht_datei}
                – gespeichert in
                <button class="link" onclick={() => exportOeffnen(bericht!.bericht_datei!)}>Hinweise.txt</button>
              {/if}
            </summary>
            {#each bericht.hinweise as h, i (i)}
              <div class="hinweis">#{h.position} {h.zeichen}: {h.hinweis.text}</div>
            {/each}
          </details>
        {/if}
      {/if}
    </div>
    <footer>
      {#if laeuft}
        <button onclick={() => api.exportAbbrechen()}>Abbrechen</button>
      {/if}
      <span class="spacer"></span>
      <button onclick={zu} disabled={laeuft}>Schließen</button>
      <button
        class="primary"
        onclick={starten}
        disabled={laeuft || store.posten.length === 0 || !geprueft || blockiert.length > 0}
      >
        Export starten
      </button>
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
    z-index: 10;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(640px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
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
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .inhalt {
    padding: 12px 16px;
    overflow-x: hidden;
    overflow-y: auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .formate {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .format {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 8px 10px;
    cursor: pointer;
  }
  .format.aktiv {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .hintergrund {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    margin: 0;
    padding: 0;
    border: none;
    min-width: 0;
  }
  .hintergrund legend {
    padding: 0 0 4px;
    font-weight: 600;
  }
  .ziel {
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
  .fortschritt {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  progress {
    width: 100%;
  }
  .ergebnis {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    color: var(--ok);
  }
  .ergebnis button {
    margin-left: auto;
  }
  .link {
    border: none;
    background: none;
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
  }
  ul {
    margin: 4px 0 0;
    padding-left: 18px;
  }
  @media (max-width: 760px) {
    .dialog {
      width: 100vw;
      height: 100dvh;
      max-height: 100dvh;
      border-radius: 0;
    }
    footer {
      flex-wrap: wrap;
    }
    .hintergrund {
      grid-template-columns: 1fr;
    }
  }
</style>
