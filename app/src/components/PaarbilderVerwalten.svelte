<script lang="ts">
  // Alle dauerhaft hinterlegten Bilder zu den Zeichen: ansehen und entfernen. Zeigt auch Bilder,
  // deren Vorlage es nicht mehr gibt (umbenannt oder verschoben).
  import { fehlerText } from "../lib/api";
  import { paarbildAdresse, paarbilder, type Paarbild } from "../lib/paarbilder.svelte";
  import { store } from "../lib/store.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  paarbilder.laden().catch((e) => (fehler = fehlerText(e)));

  /** Dateiname ohne Endung, Unterstriche als Leerzeichen (wie auf den Karten). */
  function name(b: Paarbild): string {
    return (b.vorlage.split("/").pop() ?? b.vorlage).replace(/\.[^.]+$/, "").replace(/_/g, " ");
  }

  async function entfernen(b: Paarbild): Promise<void> {
    if (laeuft) return;
    const ok = await store.bestaetigen("Bild entfernen", `Das Bild zu „${name(b)}“ entfernen? Die Karte zeigt dann wieder den Namen.`, "Entfernen");
    if (!ok) return;
    laeuft = true;
    fehler = null;
    try {
      await paarbilder.entfernen(b);
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  /** Escape schliesst nur dieses Fenster, nicht auch den Spiele-Dialog darunter. */
  function taste(e: KeyboardEvent): void {
    if (e.key !== "Escape" || store.rueckfrage) return;
    e.stopImmediatePropagation();
    schliessen();
  }
</script>

<svelte:window onkeydowncapture={taste} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="bilder-titel">
    <header>
      <h3 id="bilder-titel">Hinterlegte Bilder ({paarbilder.liste.length})</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>
    <div class="inhalt">
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if paarbilder.liste.length === 0}
        <p class="muted">Noch keine Bilder. In der Auswahl legst du sie über „＋ Bild“ neben dem Zeichen fest.</p>
      {:else}
        <ul>
          {#each paarbilder.liste as b (b.vorlage)}
            <li>
              <img src={paarbildAdresse(b)} alt="" loading="lazy" />
              <span class="text">
                <strong>{name(b)}</strong>
                <span class="muted klein">{b.vorlage}</span>
                {#if b.pfad === null}<span class="fehlt klein">Vorlage gibt es nicht mehr (umbenannt oder verschoben)</span>{/if}
              </span>
              <button class="gefahr" onclick={() => entfernen(b)} disabled={laeuft}>Entfernen</button>
            </li>
          {/each}
        </ul>
      {/if}
      <p class="muted klein">Die Bilder gelten für alle mit dem Zugangscode und bleiben über alle Spielsitzungen gespeichert.</p>
    </div>
    <footer><span class="spacer"></span><button onclick={schliessen}>Schließen</button></footer>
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
    width: min(640px, 100%);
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
  h3 {
    margin: 0;
  }
  .inhalt {
    padding: 0 16px;
    overflow: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
    border-bottom: 1px solid var(--border);
  }
  li img {
    flex: none;
    width: 64px;
    height: 64px;
    object-fit: contain;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: 6px;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow-wrap: anywhere;
  }
  .klein {
    font-size: 12px;
  }
  .fehlt {
    color: var(--warn);
  }
  .gefahr {
    color: var(--danger);
  }
</style>
