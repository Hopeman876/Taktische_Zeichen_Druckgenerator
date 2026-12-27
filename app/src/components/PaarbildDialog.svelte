<script lang="ts">
  // Bild zu einem Zeichen dauerhaft hinterlegen, ersetzen oder entfernen (Online-Memory).
  import { fehlerText } from "../lib/api";
  import { paarbildAdresse, paarbilder } from "../lib/paarbilder.svelte";
  import type { VorlageInfo } from "../lib/types";
  import Miniatur from "./Miniatur.svelte";

  let { info, name, schliessen }: { info: VorlageInfo; name: string; schliessen: () => void } = $props();

  const MINIATUR_PX = 160;

  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let auswahl: HTMLInputElement | undefined = $state();
  const bild = $derived(paarbilder.fuer(info));

  async function ausfuehren(arbeit: () => Promise<void>): Promise<void> {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      await arbeit();
    } catch (e) {
      fehler = e instanceof Error ? e.message : fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  async function gewaehlt(e: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    const feld = e.currentTarget;
    const datei = feld.files?.[0];
    if (datei && info.vorlage.art === "datei") {
      const { pfad } = info.vorlage;
      await ausfuehren(() => paarbilder.hinterlegen(pfad, datei));
    }
    // Dieselbe Datei soll sich danach noch einmal waehlen lassen
    feld.value = "";
  }

  /** Escape schliesst nur dieses Fenster, nicht auch den Spiele-Dialog darunter. */
  function taste(e: KeyboardEvent): void {
    if (e.key !== "Escape") return;
    e.stopImmediatePropagation();
    schliessen();
  }
</script>

<svelte:window onkeydowncapture={taste} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="paarbild-titel">
    <header>
      <h3 id="paarbild-titel">Bild zu „{name}“</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>
    <div class="inhalt">
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      <div class="paar">
        <div class="karte"><Miniatur vorlage={info} px={MINIATUR_PX} /></div>
        <div class="karte" class:leer={!bild}>
          {#if bild}<img src={paarbildAdresse(bild)} alt="Hinterlegtes Bild" />{:else}<strong>{name}</strong>{/if}
        </div>
      </div>
      <p class="muted">
        Im Online-Memory zeigt die zweite Karte dieses Bild statt des Namens, z. B. ein Foto des echten Fahrzeugs. Es bleibt
        für alle weiteren Spiele gespeichert.
      </p>
    </div>
    <footer>
      {#if bild}
        <button class="gefahr" disabled={laeuft} onclick={() => ausfuehren(() => paarbilder.entfernen(bild))}>Bild entfernen</button>
      {/if}
      <span class="spacer"></span>
      <button class="primary" disabled={laeuft} onclick={() => auswahl?.click()}>
        {laeuft ? "Speichere …" : bild ? "Anderes Bild wählen…" : "Bild wählen…"}
      </button>
      <button onclick={schliessen}>Fertig</button>
      <input bind:this={auswahl} type="file" accept="image/*" hidden onchange={gewaehlt} />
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
    padding: 12px;
    z-index: 15;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(480px, 100%);
    max-height: calc(100dvh - 24px);
    overflow: auto;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 12px 16px;
  }
  h3 {
    margin: 0;
    overflow-wrap: anywhere;
    min-width: 0;
  }
  .inhalt {
    padding: 0 16px;
  }
  .paar {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }
  .karte {
    aspect-ratio: 1;
    background: #fff;
    color: #1c2430;
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
    display: grid;
    place-items: center;
    text-align: center;
    overflow: hidden;
    overflow-wrap: anywhere;
    min-width: 0;
  }
  .karte.leer {
    border-style: dashed;
  }
  .karte img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    min-height: 0;
  }
  .gefahr {
    color: var(--danger);
  }
</style>
