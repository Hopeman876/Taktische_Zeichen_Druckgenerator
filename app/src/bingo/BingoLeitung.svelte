<script lang="ts">
  // Spielleitung: Teilnahme-Link/QR-Code, Warteraum bestaetigen, Runden starten, ziehen,
  // Meldungen pruefen. Die gezogenen Zeichen lassen sich gross zeigen (Beamer).
  import { onDestroy } from "svelte";
  import {
    fehlerText,
    folgen,
    leitungApi,
    MODI,
    teilnahmeLink,
    type Aktion,
    type BingoModus,
    type BingoZeichen,
    type LeitungAnsicht,
  } from "../lib/bingo";

  let { token }: { token: string } = $props();

  /** Feldgroessen wie beim Druck-Bingo (tz-core grenzen::BINGO_FELD). */
  const FELDER = [3, 4, 5];
  const STANDARD_FELD = 5;

  const api = leitungApi(token);
  let ansicht = $state<LeitungAnsicht | null>(null);
  let zeichen = $state<BingoZeichen[]>([]);
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  let qr = $state<string | null>(null);
  let kopiert = $state(false);
  let gross = $state(false);

  // Einstellungen der naechsten Runde
  let groesse = $state(STANDARD_FELD);
  let joker = $state(true);
  let auswahl = $state<number[] | null>(null);

  const stopp = folgen(
    api.lesen,
    (a) => {
      ansicht = a;
      if (qr === null) void qrLaden(a.teilnahme);
    },
    () => (beendet = true),
    (f) => (verbindung = f),
  );
  onDestroy(stopp);

  api
    .zeichen()
    .then((z) => {
      zeichen = z;
      auswahl ??= z.map((x) => x.nr);
    })
    .catch((e) => (meldung = fehlerText(e)));

  async function qrLaden(teilnahme: string): Promise<void> {
    try {
      qr = (await api.qr(teilnahmeLink(teilnahme))).svg;
    } catch (e) {
      meldung = fehlerText(e);
    }
  }

  async function aktion(a: Aktion, frage: string | null = null): Promise<void> {
    if (laeuft || (frage && !confirm(frage))) return;
    laeuft = true;
    meldung = null;
    try {
      await api.aktion(a);
    } catch (e) {
      meldung = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  async function linkKopieren(): Promise<void> {
    if (!ansicht) return;
    try {
      await navigator.clipboard.writeText(teilnahmeLink(ansicht.teilnahme));
      kopiert = true;
      setTimeout(() => (kopiert = false), 2000);
    } catch {
      meldung = "Kopieren nicht möglich – bitte den Link markieren und kopieren.";
    }
  }

  function umschalten(nr: number): void {
    const a = auswahl ?? [];
    auswahl = a.includes(nr) ? a.filter((n) => n !== nr) : [...a, nr];
  }

  const runde = $derived(ansicht?.runde ?? null);
  const rundeLaeuft = $derived(runde?.laeuft ?? false);
  const jokerAktiv = $derived(joker && groesse % 2 === 1);
  const noetig = $derived(groesse * groesse - (jokerAktiv ? 1 : 0));
  const gewaehlt = $derived(auswahl?.length ?? 0);
  const namen = $derived(Object.fromEntries(zeichen.map((z) => [z.nr, z])));
  const letzte = $derived(runde && runde.gezogen.length > 0 ? namen[runde.gezogen[runde.gezogen.length - 1]] : null);
  const rest = $derived(runde ? runde.zeichen.length - runde.gezogen.length : 0);
  const wartende = $derived(ansicht?.teilnehmer.filter((t) => !t.karte).length ?? 0);
</script>

<main class="seite">
  <header>
    <h1>Bingo – Spielleitung</h1>
    {#if ansicht}
      <div class="segment" role="group" aria-label="Modus">
        {#each MODI as m (m.id)}
          <button
            class:aktiv={ansicht.modus === m.id}
            title={m.text}
            onclick={() => aktion({ aktion: "modus", modus: m.id as BingoModus })}
          >
            {m.label}
          </button>
        {/each}
      </div>
      <span class="spacer"></span>
      <button
        class="gefahr"
        onclick={() =>
          aktion(
            { aktion: "sitzung_beenden" },
            "Spielsitzung beenden? Alle Teilnehmer, Karten und Runden werden gelöscht, der Link wird ungültig.",
          )}
      >
        Spielsitzung beenden
      </button>
    {/if}
  </header>

  {#if verbindung}<div class="hinweis fehler">Verbindung unterbrochen: {verbindung}</div>{/if}
  {#if meldung}<div class="hinweis fehler">{meldung}</div>{/if}

  {#if beendet}
    <section class="box"><h2>Spielsitzung beendet</h2><p>Alle Daten dieser Spielsitzung sind gelöscht.</p></section>
  {:else if !ansicht}
    <p class="muted">Lade …</p>
  {:else}
    <p class="hinweis info">
      Diese Seite ist dein <strong>Leitungs-Link</strong> – als Lesezeichen speichern und nicht weitergeben. Wer ihn hat, leitet
      das Spiel.
    </p>
    <div class="spalten">
      <section class="box teilnahme">
        <h2>Teilnahme-Link</h2>
        {#if qr}<div class="qr" aria-label="QR-Code des Teilnahme-Links">{@html qr}</div>{/if}
        <code class="link">{teilnahmeLink(ansicht.teilnahme)}</code>
        <button onclick={linkKopieren}>{kopiert ? "Kopiert ✓" : "Link kopieren"}</button>
      </section>

      <section class="box">
        <h2>Teilnehmer ({ansicht.teilnehmer.length}/{ansicht.max_teilnehmer})</h2>
        {#if ansicht.teilnehmer.length === 0}
          <p class="muted">Noch niemand beigetreten.</p>
        {:else}
          <ul class="liste">
            {#each ansicht.teilnehmer as t (t.id)}
              <li>
                <span class="name">{t.name}</span>
                {#if t.uebernahme}
                  <span class="marke warn">will auf neues Gerät</span>
                  <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: t.id, erlauben: true })}>Erlauben</button>
                  <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: t.id, erlauben: false })}>Ablehnen</button>
                {/if}
                {#if !t.karte}
                  <span class="marke">{rundeLaeuft ? "ab nächster Runde" : "wartet"}</span>
                {:else}
                  <span class="muted">{t.treffer} Treffer · {t.markiert} markiert</span>
                  {#if t.gewonnen}<span class="marke ok">Bingo möglich</span>{/if}
                {/if}
                <span class="spacer"></span>
                <button
                  class="ghost icon"
                  aria-label="{t.name} entfernen"
                  onclick={() => aktion({ aktion: "entfernen", teilnehmer: t.id }, `„${t.name}“ entfernen?`)}>✕</button
                >
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    </div>

    {#if rundeLaeuft && runde}
      <section class="box ziehung" class:gross>
        <div class="zeile">
          <h2>Runde {runde.nr} · {runde.groesse} × {runde.groesse}{runde.joker ? " mit Joker" : ""}</h2>
          <span class="spacer"></span>
          <button onclick={() => (gross = !gross)}>{gross ? "Normale Ansicht" : "Groß anzeigen"}</button>
        </div>
        <div class="aktuell" aria-live="polite">
          {#if letzte}
            <img src={letzte.bild} alt="" />
            <strong>{letzte.name}</strong>
          {:else}
            <span class="muted">Noch nichts gezogen.</span>
          {/if}
        </div>
        <div class="zeile">
          <button class="primary ziehen" onclick={() => aktion({ aktion: "ziehen" })} disabled={laeuft || rest === 0}>
            Zeichen ziehen
          </button>
          <span class="muted">{runde.gezogen.length} gezogen, {rest} übrig</span>
          <span class="spacer"></span>
          <button onclick={() => aktion({ aktion: "runde_beenden" }, "Runde beenden?")}>Runde beenden</button>
        </div>
        {#if ansicht.meldungen.length > 0}
          <h3>Bingo-Meldungen</h3>
          <ul class="liste">
            {#each ansicht.meldungen as m, i (i)}
              <li>
                <span class="name">{m.name}</span>
                <span class="marke" class:ok={m.gueltig} class:fehler={!m.gueltig}>{m.gueltig ? "gültig" : "ungültig"}</span>
                <span class="muted">nach {m.nach_ziehung} Ziehungen</span>
              </li>
            {/each}
          </ul>
        {/if}
        {#if runde.gezogen.length > 1}
          <details>
            <summary>Bisher gezogen ({runde.gezogen.length})</summary>
            <ol>
              {#each runde.gezogen as nr (nr)}<li>{namen[nr]?.name ?? nr}</li>{/each}
            </ol>
          </details>
        {/if}
      </section>
    {:else}
      <section class="box">
        <h2>{runde ? `Nächste Runde (${runde.nr + 1})` : "Erste Runde"}</h2>
        {#if runde}<p class="muted">Runde {runde.nr} ist beendet. Alle Teilnehmer bekommen neue Karten.</p>{/if}
        <div class="zeile">
          <label>
            Feld
            <select bind:value={groesse}>
              {#each FELDER as f (f)}<option value={f}>{f} × {f}</option>{/each}
            </select>
          </label>
          <label class="check" title="Nur bei ungerader Feldgröße (Mitte)">
            <input type="checkbox" bind:checked={joker} disabled={groesse % 2 === 0} /> Joker
          </label>
          <span class="muted">{gewaehlt} Zeichen gewählt, mindestens {noetig} nötig</span>
        </div>
        <details>
          <summary>Zeichen für diese Runde ({gewaehlt} von {zeichen.length})</summary>
          <div class="zeile">
            <button onclick={() => (auswahl = zeichen.map((z) => z.nr))}>Alle</button>
            <button onclick={() => (auswahl = [])}>Keine</button>
          </div>
          <div class="kacheln">
            {#each zeichen as z (z.nr)}
              <button class="kachel" class:gewaehlt={auswahl?.includes(z.nr)} onclick={() => umschalten(z.nr)} title={z.name}>
                <img src={z.bild} alt="" />
                <span>{z.name}</span>
              </button>
            {/each}
          </div>
        </details>
        <div class="zeile">
          <button
            class="primary gross-knopf"
            disabled={laeuft || ansicht.teilnehmer.length === 0 || gewaehlt < noetig}
            onclick={() =>
              aktion(
                { aktion: "starten", groesse, joker: jokerAktiv, zeichen: auswahl ?? [] },
                wartende > 0 ? `Alle ${ansicht?.teilnehmer.length} Teilnehmer sind da? Danach werden die Karten erstellt.` : null,
              )}
          >
            Alle sind da – Runde starten
          </button>
          {#if ansicht.teilnehmer.length === 0}<span class="muted">Warte auf Teilnehmer …</span>{/if}
        </div>
      </section>
    {/if}
  {/if}
</main>

<style>
  .seite {
    max-width: 1200px;
    margin: 0 auto;
    padding: 12px max(12px, env(safe-area-inset-right)) max(16px, env(safe-area-inset-bottom)) max(12px, env(safe-area-inset-left));
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  header,
  .zeile {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: 20px;
    color: var(--accent);
  }
  h2 {
    margin: 0;
    font-size: 16px;
  }
  h3 {
    margin: 8px 0 0;
    font-size: 14px;
  }
  .spalten {
    display: grid;
    grid-template-columns: minmax(0, 340px) minmax(0, 1fr);
    gap: 12px;
  }
  .box {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .box p {
    margin: 0;
  }
  .qr :global(svg) {
    width: 100%;
    max-width: 300px;
    height: auto;
    display: block;
    margin: 0 auto;
  }
  .link {
    overflow-wrap: anywhere;
    font-size: 12px;
    background: var(--panel-2);
    padding: 6px;
    border-radius: var(--radius);
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .liste li {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding: 4px 0;
    border-bottom: 1px solid var(--border);
  }
  .name {
    font-weight: 600;
  }
  .marke {
    font-size: 12px;
    padding: 1px 8px;
    border-radius: 10px;
    background: var(--panel-2);
    border: 1px solid var(--border);
  }
  .marke.ok {
    color: var(--ok);
    border-color: var(--ok);
  }
  .marke.warn {
    color: var(--warn);
    background: var(--warn-soft);
  }
  .marke.fehler {
    color: var(--danger);
    border-color: var(--danger);
  }
  .segment {
    display: flex;
  }
  .segment button {
    border-radius: 0;
    margin-left: -1px;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
  }
  .segment button:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  .gefahr {
    color: var(--danger);
  }
  .aktuell {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 120px;
    font-size: 26px;
  }
  .aktuell img {
    width: 120px;
    height: 120px;
    object-fit: contain;
  }
  /* Beamer: Ziehung bildschirmfuellend ueber allem anderen */
  .ziehung.gross {
    position: fixed;
    inset: 0;
    z-index: 10;
    border-radius: 0;
    overflow: auto;
  }
  .ziehung.gross .aktuell {
    flex-direction: column;
    justify-content: center;
    font-size: clamp(32px, 6vw, 72px);
    min-height: 50vh;
    text-align: center;
  }
  .ziehung.gross .aktuell img {
    width: min(40vh, 60vw);
    height: min(40vh, 60vw);
  }
  .ziehen,
  .gross-knopf {
    font-size: 18px;
    padding: 10px 18px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: 6px;
    margin-top: 8px;
  }
  .kachel {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px;
    white-space: normal;
    opacity: 0.45;
  }
  .kachel.gewaehlt {
    opacity: 1;
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .kachel img {
    width: 64px;
    height: 64px;
    object-fit: contain;
  }
  .kachel span {
    font-size: 11px;
    overflow-wrap: anywhere;
    text-align: center;
  }
  details ol {
    margin: 6px 0 0;
    padding-left: 22px;
    columns: 2;
  }
  @media (max-width: 760px) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
