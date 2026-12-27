<script lang="ts">
  // Teilnehmer-Seite: beitreten mit Namen, warten, Karte spielen. Fuer das Handy gebaut.
  import { onDestroy } from "svelte";
  import { fehlerText, folgen, spielerApi, type SpielerAnsicht } from "../lib/bingo";

  let { token }: { token: string } = $props();

  const api = spielerApi(token);
  let ansicht = $state<SpielerAnsicht | null>(null);
  let bilder = $state<Record<number, string>>({});
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  /** Hinweis zur letzten eigenen Aktion; gilt nur fuer die Runde, in der er entstand. */
  let hinweis = $state<{ text: string; runde: number | null } | null>(null);
  let name = $state("");
  let laeuft = $state(false);

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      ansicht = a;
      if (a.ich && a.ich.status !== "uebernahme" && Object.keys(bilder).length === 0) void bilderLaden();
    },
    () => (beendet = true),
    (f) => (verbindung = f),
  );
  onDestroy(verfolgung.stopp);

  async function bilderLaden(): Promise<void> {
    try {
      const liste = await api.bilder();
      bilder = Object.fromEntries(liste.map((z) => [z.nr, z.bild]));
    } catch {
      // Bilder kommen mit der naechsten Aktualisierung erneut
    }
  }

  function zeigen(text: string): void {
    hinweis = { text, runde: ansicht?.runde?.nr ?? null };
  }

  async function beitreten(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (laeuft) return;
    laeuft = true;
    hinweis = null;
    try {
      await api.beitreten(name);
      // Sofort den Warteraum zeigen, nicht erst mit der naechsten Aktualisierung
      verfolgung.neuLaden();
    } catch (err) {
      zeigen(fehlerText(err));
    } finally {
      laeuft = false;
    }
  }

  async function markieren(feld: number): Promise<void> {
    const r = ansicht?.runde;
    if (!r || !r.laeuft) return;
    const entfernen = r.markiert.includes(feld);
    if (!entfernen && r.markiert.length >= r.anzahl_gezogen) {
      zeigen(
        r.anzahl_gezogen === 0
          ? "Es wurde noch kein Zeichen gezogen."
          : `Es wurden erst ${r.anzahl_gezogen} Zeichen gezogen – du kannst nicht mehr Felder markieren. Prüfe deine Markierungen.`,
      );
      return;
    }
    hinweis = null;
    // Sofort anzeigen; der Server bestaetigt mit der naechsten Aktualisierung
    r.markiert = entfernen ? r.markiert.filter((f) => f !== feld) : [...r.markiert, feld];
    try {
      await api.markieren(feld);
    } catch (err) {
      zeigen(fehlerText(err));
      verfolgung.neuLaden();
    }
  }

  async function bingo(): Promise<void> {
    if (laeuft) return;
    laeuft = true;
    hinweis = null;
    try {
      await api.bingo();
      verfolgung.neuLaden();
    } catch (err) {
      zeigen(fehlerText(err));
    } finally {
      laeuft = false;
    }
  }

  const runde = $derived(ansicht?.runde ?? null);
  const letzte = $derived(runde?.gezogen?.length ? runde.gezogen[runde.gezogen.length - 1] : null);
  /** Hinweise aus einer frueheren Runde nicht mehr zeigen. */
  const aktuellerHinweis = $derived(hinweis && hinweis.runde === (runde?.nr ?? null) ? hinweis.text : null);
</script>

<main class="seite" class:spielt={!!runde}>
  <header>
    <h1>Bingo</h1>
    {#if ansicht?.ich}<span class="muted">{ansicht.ich.name}</span>{/if}
  </header>

  {#if verbindung}<div class="hinweis fehler">Verbindung unterbrochen: {verbindung}</div>{/if}

  {#if beendet}
    <section class="karte-box">
      <h2>Spiel beendet</h2>
      <p>Die Spielleitung hat diese Spielsitzung beendet. Danke fürs Mitspielen!</p>
    </section>
  {:else if !ansicht}
    <p class="muted">Lade …</p>
  {:else if !ansicht.ich}
    <form class="karte-box" onsubmit={beitreten}>
      <h2>Mitspielen</h2>
      <p class="muted">Gib einen Namen ein, unter dem dich die Spielleitung sieht. Er gilt nur für dieses Spiel.</p>
      <input bind:value={name} maxlength="30" autocomplete="nickname" placeholder="Dein Name" aria-label="Dein Name" />
      <button class="primary gross" type="submit" disabled={laeuft || name.trim() === ""}>Beitreten</button>
    </form>
  {:else if ansicht.ich.status === "uebernahme"}
    <section class="karte-box">
      <h2>Warte auf die Spielleitung</h2>
      <p>
        Den Namen „{ansicht.ich.name}“ gibt es schon. Die Spielleitung muss bestätigen, dass du es bist – dann
        geht es auf diesem Gerät weiter.
      </p>
    </section>
  {:else if !runde}
    <section class="karte-box dabei">
      <h2>Du bist dabei, {ansicht.ich.name}!</h2>
      {#if ansicht.runde_laeuft}
        <p>Die Runde läuft bereits. Du spielst ab der nächsten Runde mit.</p>
      {:else}
        <p>Warte, bis die Spielleitung die Runde startet. Deine Karte erscheint dann hier.</p>
      {/if}
      <p class="muted">{ansicht.mitspieler} Mitspieler</p>
    </section>
  {:else}
    <div class="status">
      <span>Runde {runde.nr}</span>
      <span class="muted">{runde.anzahl_gezogen} gezogen · {runde.markiert.length} markiert</span>
      {#if !runde.laeuft}<strong>Runde beendet</strong>{/if}
    </div>
    {#if runde.gezogen}
      <div class="letzte" aria-live="polite">
        <span>{#if letzte}Gezogen: <strong>{letzte.name}</strong>{:else}Noch nichts gezogen.{/if}</span>
      </div>
    {/if}
    <div class="raster" style:grid-template-columns="repeat({runde.groesse}, minmax(0, 1fr))">
      {#each runde.felder as f, i (i)}
        {#if f === null}
          <div class="zelle joker">JOKER</div>
        {:else}
          <button
            class="zelle"
            class:markiert={runde.markiert.includes(i)}
            onclick={() => markieren(i)}
            disabled={!runde.laeuft}
            aria-pressed={runde.markiert.includes(i)}
            aria-label="Feld {i + 1}"
          >
            {#if bilder[f]}<img src={bilder[f]} alt="" />{/if}
          </button>
        {/if}
      {/each}
    </div>
    <button class="primary gross bingo" onclick={bingo} disabled={laeuft || !runde.laeuft}>Bingo!</button>
    <!-- Hinweise nach dem Knopf und am unteren Rand haftend: sichtbar, ohne etwas zu verschieben -->
    {#if runde.meldung === true}
      <div class="hinweis ok melden">BINGO! Die Spielleitung sieht deine Meldung.</div>
    {:else if runde.meldung === false}
      <div class="hinweis melden">
        Leider kein gültiges Bingo: Eine Reihe, Spalte oder Diagonale muss vollständig markiert sein, und alle
        markierten Zeichen darin müssen gezogen sein.
      </div>
    {/if}
    {#if aktuellerHinweis}<div class="hinweis fehler melden">{aktuellerHinweis}</div>{/if}
    {#if runde.gezogen && runde.gezogen.length > 1}
      <details>
        <summary>Bisher gezogen ({runde.gezogen.length})</summary>
        <ol>
          {#each runde.gezogen as g (g.nr)}<li>{g.name}</li>{/each}
        </ol>
      </details>
    {/if}
  {/if}
  {#if aktuellerHinweis && !runde}<div class="hinweis fehler">{aktuellerHinweis}</div>{/if}
</main>

<style>
  .seite {
    max-width: 560px;
    margin: 0 auto;
    padding: max(12px, env(safe-area-inset-top)) 12px max(16px, env(safe-area-inset-bottom));
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }
  h1 {
    margin: 0;
    font-size: 22px;
    color: var(--accent);
  }
  h2 {
    margin: 0 0 6px;
    font-size: 18px;
  }
  .karte-box {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .dabei {
    border-color: var(--ok);
    border-width: 2px;
  }
  .dabei h2 {
    color: var(--ok);
  }
  .karte-box p {
    margin: 0;
  }
  input {
    font-size: 17px;
    padding: 10px;
  }
  .gross {
    font-size: 18px;
    padding: 12px;
  }
  .status {
    display: flex;
    gap: 12px;
    align-items: baseline;
  }
  .letzte {
    background: var(--accent-soft);
    border-radius: var(--radius);
    padding: 6px 12px;
    font-size: 17px;
    line-height: 1.25;
    /* Platz fuer zwei Zeilen, damit die Karte bei langen Namen nicht springt */
    min-height: calc(2.5em + 12px);
    display: grid;
    align-content: center;
  }
  .raster {
    /* Karte und Bingo-Knopf passen zusammen ins Fenster */
    --rest: 260px;
    width: min(100%, max(200px, 100dvh - var(--rest)));
    margin: 0 auto;
    display: grid;
    gap: 4px;
    background: var(--accent);
    padding: 4px;
    border-radius: 8px;
  }
  .zelle {
    aspect-ratio: 1;
    min-width: 0;
    background: #fff;
    border: none;
    border-radius: 4px;
    padding: 0;
    position: relative;
    overflow: hidden;
  }
  /* Bild absolut in die Zelle einpassen: hohe Grafiken duerfen die Zeile nicht strecken */
  .zelle img {
    position: absolute;
    inset: 5%;
    width: 90%;
    height: 90%;
    object-fit: contain;
  }
  .zelle.markiert::after {
    content: "";
    position: absolute;
    inset: 6%;
    border: 5px solid var(--danger);
    border-radius: 50%;
    pointer-events: none;
  }
  .zelle:disabled {
    cursor: default;
    opacity: 1;
  }
  .joker {
    display: grid;
    place-items: center;
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 700;
    font-size: 13px;
  }
  .bingo {
    font-size: 22px;
    font-weight: 700;
  }
  .hinweis.ok {
    background: #e7f6ec;
    color: var(--ok);
    font-weight: 600;
  }
  details ol {
    margin: 6px 0 0;
    padding-left: 22px;
  }
  /* Zeilenumbrueche im Quelltext nicht anzeigen (global: white-space: pre-line) */
  .hinweis {
    white-space: normal;
  }
  .melden {
    position: sticky;
    bottom: 8px;
    z-index: 1;
    box-shadow: var(--shadow);
  }
  /* Handy quer: Karte links, alles andere daneben */
  @media (orientation: landscape) and (max-height: 500px) {
    .seite.spielt {
      max-width: none;
      display: grid;
      grid-template: repeat(9, auto) 1fr / auto minmax(0, 1fr);
      gap: 0 12px;
    }
    .seite.spielt > * {
      grid-column: 2;
      margin-bottom: 8px;
    }
    .seite.spielt > .raster {
      grid-column: 1;
      grid-row: 1 / -1;
      width: calc(100dvh - 24px);
      align-self: start;
    }
  }
</style>
