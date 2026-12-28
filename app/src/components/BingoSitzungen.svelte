<script lang="ts">
  // Uebersicht der Spielsitzungen aller Online-Spiele (Bingo, Schiffe versenken, Memory; mit Zugangscode):
  // anzeigen, gezielt loeschen und als Leitung oeffnen - auf jedem Geraet, sofern der Server oder
  // dieser Browser den Link kennt.
  import {
    fehlerText,
    gemerkteAbgleichen,
    gemerkteLeitungen,
    leitungHolen,
    leitungsLink,
    MODI,
    sitzungenLaden,
    sitzungLoeschen,
    type SitzungInfo,
    type SitzungsUebersicht,
  } from "../lib/bingo";
  import { MODI as MEMORY_MODI } from "../lib/memory";
  import { store } from "../lib/store.svelte";
  import { wartefensterOeffnen } from "../lib/wartefenster";

  let {
    schliessen,
    beispiel,
  }: {
    schliessen: () => void;
    /** Beispieldaten der Einfuehrungstour statt der Liste vom Server (nichts wird geaendert). */
    beispiel?: SitzungsUebersicht;
  } = $props();

  const SEKUNDEN_JE_TAG = 24 * 3600;
  const MS_JE_SEKUNDE = 1000;

  let sitzungen = $state<SitzungInfo[] | null>(null);
  let inaktivTage = $state(0);
  let gemerkt = $state<Record<string, string>>({});
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  async function laden(): Promise<void> {
    fehler = null;
    try {
      const u = beispiel ?? (await sitzungenLaden());
      sitzungen = u.sitzungen;
      inaktivTage = u.inaktiv_tage;
      // Beispiele kennen die gemerkten Links dieses Browsers nicht: dort nichts abgleichen
      if (beispiel) return;
      gemerkteAbgleichen(u.sitzungen.map((s) => s.id));
      gemerkt = gemerkteLeitungen();
    } catch (e) {
      fehler = fehlerText(e);
    }
  }
  void laden();

  function zeit(sekunden: number): string {
    return new Date(sekunden * MS_JE_SEKUNDE).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" });
  }

  /** Spiel und (Bingo, Memory) Modus, z. B. „Bingo · Vor Ort“. */
  function spielLabel(s: SitzungInfo): string {
    if (s.spielart === "schiffe") return "Schiffe versenken";
    if (s.spielart === "memory") return `Memory · ${MEMORY_MODI.find((m) => m.id === s.modus)?.label ?? s.modus}`;
    return `Bingo · ${MODI.find((m) => m.id === s.modus)?.label ?? s.modus}`;
  }

  function titel(s: SitzungInfo): string {
    return s.bezeichnung || "Ohne Bezeichnung";
  }

  async function loeschen(s: SitzungInfo): Promise<void> {
    if (laeuft) return;
    const ok = await store.bestaetigen(
      "Spielsitzung löschen?",
      `„${titel(s)}“: Alle Teilnehmer und Runden werden gelöscht, Leitungs- und Teilnahme-Link werden ungültig.`,
      "Löschen",
    );
    if (!ok) return;
    laeuft = true;
    try {
      await sitzungLoeschen(s.id);
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
    await laden();
  }

  async function oeffnen(s: SitzungInfo): Promise<void> {
    // Fenster sofort oeffnen (sonst blockiert der Browser es nach dem Warten auf den Server)
    const fenster = wartefensterOeffnen();
    try {
      const token = gemerkt[s.id] ?? (await leitungHolen(s.id));
      gemerkt = gemerkteLeitungen();
      const link = leitungsLink(token, s.spielart);
      if (fenster) {
        fenster.opener = null;
        fenster.location.href = link;
      } else {
        location.href = link;
      }
    } catch (e) {
      fenster?.close();
      fehler = fehlerText(e);
    }
  }

  function taste(e: KeyboardEvent): void {
    if (e.key === "Escape" && !store.rueckfrage) schliessen();
  }
</script>

<svelte:window onkeydown={taste} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="sitzungen-titel">
    <header>
      <h3 id="sitzungen-titel">Online-Spiele: Spielsitzungen</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={() => void laden()} title="Liste neu laden">Neu laden</button>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>

    <div class="inhalt">
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if sitzungen === null}
        {#if !fehler}<p class="muted">Lade …</p>{/if}
      {:else if sitzungen.length === 0}
        <p class="muted">Es gibt keine Spielsitzungen.</p>
      {:else}
        <ul class="liste" data-tour="sitzungen-liste">
          {#each sitzungen as s (s.id)}
            <li>
              <div class="text">
                <strong class:ohne={!s.bezeichnung}>{titel(s)}</strong>
                <span class="muted klein">
                  {spielLabel(s)} · {s.teilnehmer} Teilnehmer · {s.runden}
                  {s.runden === 1 ? "Runde" : "Runden"}{s.runde_laeuft ? " (läuft)" : ""}
                </span>
                <span class="muted klein">
                  Angelegt {zeit(s.angelegt)} · zuletzt aktiv {zeit(s.aktiv)} · wird ohne Aktivität am
                  {zeit(s.aktiv + inaktivTage * SEKUNDEN_JE_TAG)} gelöscht
                </span>
              </div>
              <div class="knoepfe">
                {#if gemerkt[s.id] || s.oeffnen}
                  <button onclick={() => oeffnen(s)} title="Spielleitung in einem neuen Tab öffnen">Öffnen</button>
                {/if}
                <button class="gefahr" onclick={() => loeschen(s)} disabled={laeuft}>Löschen</button>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
      <p class="muted klein">
        „Öffnen“ startet die Spielleitung auf diesem Gerät, auch wenn die Sitzung woanders angelegt wurde. Fehlt der
        Knopf, stammt die Sitzung aus einer älteren Version: Einmal über den ursprünglichen Leitungslink geöffnet, geht
        es danach auch hier.
      </p>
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
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(680px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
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
    min-width: 220px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ohne {
    font-style: italic;
    font-weight: normal;
  }
  .klein {
    font-size: 12px;
  }
  .knoepfe {
    display: flex;
    gap: 6px;
  }
  .gefahr {
    color: var(--danger);
  }
  p {
    margin: 0;
  }
</style>
