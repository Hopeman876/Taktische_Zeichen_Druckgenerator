<script lang="ts">
  import logo from "../../src-tauri/icons/Logo.png";
  import { api, istSpieleServer, istWeb } from "../lib/api";
  import { store } from "../lib/store.svelte";

  let { schliessen }: { schliessen: () => void } = $props();
  const info = $derived(store.info);

  /** Text der GPL; `null` = ausgeblendet. */
  let lizenztext = $state<string | null>(null);

  async function lizenzUmschalten(): Promise<void> {
    lizenztext = lizenztext === null ? (await import("../../../LICENSE?raw")).default : null;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && schliessen()} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="ueber-titel">
    <img src={logo} alt="" />
    <h3 id="ueber-titel">{info?.programm}</h3>
    <p class="version">Version {info?.version}</p>
    {#if istSpieleServer}
      <p>Spiele mit taktischen Zeichen für die Ausbildung: Memory, Schiffe versenken und Bingo, gedruckt oder online.</p>
    {:else}
      <p>Bereitet taktische Zeichen (SVG/PNG-Vorlagen) mit Beschriftung als Vektor-PDF, Schnittbogen oder PNG für den Druck auf.</p>
    {/if}
    <dl>
      <dt>Copyright</dt>
      <dd>{info?.copyright}</dd>
      <dt>Lizenz</dt>
      <dd>
        Freie Software unter der GNU General Public License, Version 3 oder später ({info?.lizenz}). Du darfst sie
        weitergeben und verändern. <strong>Ohne jede Gewährleistung</strong>, Einzelheiten stehen in der Lizenz.
        <button class="link" onclick={lizenzUmschalten} aria-expanded={lizenztext !== null}>
          {lizenztext === null ? "Lizenztext anzeigen" : "Lizenztext ausblenden"}
        </button>
      </dd>
      <dt>Quellcode</dt>
      <dd>
        {#if istWeb}
          <a href={info?.quellcode} target="_blank" rel="noopener">{info?.quellcode}</a>
        {:else}
          <span class="adresse">{info?.quellcode}</span>
        {/if}
      </dd>
      <dt>Technik</dt>
      {#if istWeb}
        <dd>
          Rust (resvg, svg2pdf, axum), Svelte – Lizenztexte aller Komponenten:
          <a href="/LIZENZEN-DRITTANBIETER.txt" target="_blank" rel="noopener">LIZENZEN-DRITTANBIETER.txt</a>
        </dd>
      {:else}
        <dd>Rust (resvg, svg2pdf), Tauri, Svelte – Lizenztexte aller Komponenten in LIZENZEN-DRITTANBIETER.txt neben dem Programm</dd>
        <dt>Daten &amp; Logs</dt>
        <dd>
          <button class="link" onclick={() => api.pfadOeffnen(info?.daten_ordner ?? "")}>{info?.daten_ordner}</button>
        </dd>
      {/if}
    </dl>
    {#if lizenztext !== null}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (scrollbarer Bereich, auch per Tastatur) -->
      <pre class="lizenztext" tabindex="0">{lizenztext}</pre>
    {/if}
    <div class="knoepfe"><button class="primary" onclick={schliessen}>Schließen</button></div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 20;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100dvh - 32px);
    overflow: auto;
    padding: 20px 24px 16px;
    text-align: center;
  }
  img {
    width: 84px;
  }
  h3 {
    margin: 8px 0 0;
    font-size: 18px;
  }
  .version {
    margin: 2px 0 10px;
    color: var(--muted);
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 4px 12px;
    text-align: left;
    font-size: 13px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    min-width: 0;
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .link {
    border: none;
    background: none;
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
    text-align: left;
    white-space: normal;
    overflow-wrap: anywhere;
    max-width: 100%;
  }
  .adresse {
    user-select: text;
  }
  .lizenztext {
    max-height: 40vh;
    overflow: auto;
    margin: 12px 0 0;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    font-size: 11px;
    text-align: left;
    white-space: pre-wrap;
    user-select: text;
  }
  .knoepfe {
    display: flex;
    justify-content: flex-end;
    margin-top: 12px;
  }
  @media (max-width: 760px) {
    .dialog {
      width: 100vw;
      height: 100dvh;
      max-height: 100dvh;
      border-radius: 0;
    }
  }
</style>
