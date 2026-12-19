<script lang="ts">
  // Gespeicherte Zeichen-Sets des Spiele-Servers verwalten: umbenennen und loeschen, ohne ein Set
  // vorher laden zu muessen (die aktuelle Auswahl bleibt unberuehrt).
  import { fehlerText, zeichenSets, type ZeichenSet } from "../lib/api";
  import { store } from "../lib/store.svelte";

  let { schliessen, geaendert }: { schliessen: () => void; geaendert: () => void } = $props();

  /** Laengster Name eines Sets (wie MAX_NAME in crates/tz-spiele/src/sets.rs). */
  const MAX_NAME = 60;
  const MS_JE_SEKUNDE = 1000;

  let sets = $state<ZeichenSet[] | null>(null);
  let fehler = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  /** Set, das gerade umbenannt wird, und der neue Name. */
  let bearbeitet = $state<number | null>(null);
  let neuerName = $state("");

  async function laden(): Promise<void> {
    try {
      sets = await zeichenSets.liste();
    } catch (e) {
      fehler = fehlerText(e);
    }
  }
  void laden();

  function zeit(sekunden: number): string {
    return new Date(sekunden * MS_JE_SEKUNDE).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" });
  }

  function umbenennenStarten(s: ZeichenSet): void {
    bearbeitet = s.id;
    neuerName = s.name;
  }

  async function umbenennen(e: SubmitEvent, s: ZeichenSet): Promise<void> {
    e.preventDefault();
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      const r = await zeichenSets.umbenennen(s.id, neuerName);
      bearbeitet = null;
      meldung = `Set „${s.name}“ heißt jetzt „${r.name}“`;
      geaendert();
      await laden();
    } catch (err) {
      fehler = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  async function loeschen(s: ZeichenSet): Promise<void> {
    if (laeuft) return;
    const ok = await store.bestaetigen(
      "Set löschen",
      `Set „${s.name}“ (${s.anzahl} Zeichen) löschen? Die aktuelle Auswahl bleibt erhalten.`,
      "Löschen",
    );
    if (!ok) return;
    laeuft = true;
    fehler = null;
    try {
      await zeichenSets.loeschen(s.id);
      meldung = `Set „${s.name}“ gelöscht`;
      geaendert();
      await laden();
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  function taste(e: KeyboardEvent): void {
    if (e.key !== "Escape" || store.rueckfrage) return;
    if (bearbeitet !== null) bearbeitet = null;
    else schliessen();
  }
</script>

<svelte:window onkeydown={taste} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="sets-titel">
    <header>
      <h3 id="sets-titel">Zeichen-Sets verwalten</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>

    <div class="inhalt">
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if meldung}<div class="hinweis">{meldung}</div>{/if}
      {#if sets === null}
        {#if !fehler}<p class="muted">Lade …</p>{/if}
      {:else if sets.length === 0}
        <p class="muted">Es gibt keine gespeicherten Sets.</p>
      {:else}
        <ul class="liste">
          {#each sets as s (s.id)}
            <li>
              {#if bearbeitet === s.id}
                <form class="umbenennen" onsubmit={(e) => umbenennen(e, s)}>
                  <!-- svelte-ignore a11y_autofocus -->
                  <input bind:value={neuerName} maxlength={MAX_NAME} aria-label="Neuer Name des Sets" autofocus />
                  <button class="primary" type="submit" disabled={laeuft || neuerName.trim() === ""}>Speichern</button>
                  <button type="button" onclick={() => (bearbeitet = null)}>Abbrechen</button>
                </form>
              {:else}
                <div class="text">
                  <strong>{s.name}</strong>
                  <span class="muted klein">{s.anzahl} Zeichen · geändert {zeit(s.geaendert)}</span>
                </div>
                <div class="knoepfe">
                  <button onclick={() => umbenennenStarten(s)} disabled={laeuft}>Umbenennen</button>
                  <button class="gefahr" onclick={() => loeschen(s)} disabled={laeuft}>Löschen</button>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <footer>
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
    z-index: 20;
    padding: 12px;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(560px, 100%);
    max-height: calc(100dvh - 24px);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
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
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .liste li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    flex-wrap: wrap;
  }
  .liste li + li {
    border-top: 1px solid var(--border);
  }
  .text {
    flex: 1;
    min-width: 180px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .klein {
    font-size: 12px;
  }
  .knoepfe,
  .umbenennen {
    display: flex;
    gap: 6px;
  }
  .umbenennen {
    flex: 1;
    flex-wrap: wrap;
  }
  .umbenennen input {
    flex: 1;
    min-width: 160px;
  }
  .gefahr {
    color: var(--danger);
  }
  .hinweis {
    white-space: normal;
  }
  p {
    margin: 0;
  }
</style>
