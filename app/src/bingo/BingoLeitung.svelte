<script lang="ts">
  // Spielleitung: Teilnahme-Link/QR-Code, Warteraum bestaetigen, Runden starten, ziehen,
  // Meldungen pruefen. Die gezogenen Zeichen lassen sich gross zeigen (Beamer).
  import { onDestroy } from "svelte";
  import TeilnahmeLink from "../components/TeilnahmeLink.svelte";
  import {
    fehlerText,
    findeReihe,
    folgen,
    leitungApi,
    leitungMerken,
    leitungVergessen,
    MAX_BEZEICHNUNG,
    MODI,
    teilnahmeLink,
    type Aktion,
    type BingoLeitungApi,
    type BingoModus,
    type BingoZeichen,
    type LeitungAnsicht,
    type MeldungZeile,
  } from "../lib/bingo";

  let {
    token,
    beispiel,
  }: {
    token: string;
    /** Beispieldaten der Einfuehrungstour: nichts wird gespeichert, Meldungen sind gleich offen. */
    beispiel?: BingoLeitungApi;
  } = $props();

  /** Feldgroessen wie beim Druck-Bingo (tz-core grenzen::BINGO_FELD). */
  const FELDER = [3, 4, 5];
  const STANDARD_FELD = 5;

  // svelte-ignore state_referenced_locally
  const api = beispiel ?? leitungApi(token);
  let ansicht = $state<LeitungAnsicht | null>(null);
  let zeichen = $state<BingoZeichen[]>([]);
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  let qr = $state<string | null>(null);
  let gross = $state(false);

  // Einstellungen der naechsten Runde
  let groesse = $state(STANDARD_FELD);
  let joker = $state(true);
  let auswahl = $state<number[] | null>(null);

  // ---------------------------------------------------------------------------------------------
  // Bingo-Meldungen: Fenster, Signalton und blinkender Titel, damit keine Meldung untergeht
  // ---------------------------------------------------------------------------------------------

  const TITEL = "Bingo – Spielleitung";
  const BLINKEN_MS = 1000;
  const TON_HZ = [880, 1175];
  const TON_DAUER_S = 0.18;
  const TON_LAUTSTAERKE = 0.25;

  /** Hoechste bereits angezeigte Meldungs-Nummer (`null` = noch nichts geladen). */
  let gesehen: number | null = null;
  let offen = $state<MeldungZeile[]>([]);
  let blinker: ReturnType<typeof setInterval> | null = null;
  let audio: AudioContext | null = null;

  // Browser erlauben Ton erst nach einer Bedienung: beim ersten Klick freischalten
  document.addEventListener(
    "pointerdown",
    () => {
      try {
        audio ??= new AudioContext();
        void audio.resume();
      } catch {
        // kein Audio verfuegbar
      }
    },
    { once: true },
  );

  function signalton(): void {
    try {
      audio ??= new AudioContext();
      void audio.resume();
      const start = audio.currentTime;
      TON_HZ.forEach((hz, i) => {
        const osc = audio!.createOscillator();
        const laut = audio!.createGain();
        osc.frequency.value = hz;
        laut.gain.value = TON_LAUTSTAERKE;
        osc.connect(laut).connect(audio!.destination);
        osc.start(start + i * TON_DAUER_S);
        osc.stop(start + (i + 1) * TON_DAUER_S);
      });
    } catch {
      // Ohne Audio (z. B. vom Browser blockiert) bleibt es beim Fenster
    }
  }

  function titelBlinken(name: string): void {
    if (blinker) clearInterval(blinker);
    let an = false;
    blinker = setInterval(() => {
      an = !an;
      document.title = an ? `BINGO! ${name}` : TITEL;
    }, BLINKEN_MS);
  }

  function blinkenAus(): void {
    if (blinker) clearInterval(blinker);
    blinker = null;
    document.title = TITEL;
  }

  function neueMeldungen(a: LeitungAnsicht): void {
    const hoechste = Math.max(0, ...a.meldungen.map((m) => m.id));
    if (gesehen === null) {
      // Beim Oeffnen der Seite keine alten Meldungen als neu melden (Beispiel: gleich zeigen)
      gesehen = hoechste;
      if (beispiel) offen = a.meldungen;
      return;
    }
    const neu = a.meldungen.filter((m) => m.id > gesehen!);
    gesehen = Math.max(gesehen, hoechste);
    if (neu.length === 0) return;
    offen = [...offen, ...neu];
    signalton();
    titelBlinken(neu[neu.length - 1].name);
  }

  function meldungSchliessen(): void {
    offen = offen.slice(1);
    if (offen.length === 0) blinkenAus();
  }

  async function ausMeldungBeenden(): Promise<void> {
    offen = [];
    blinkenAus();
    await aktion({ aktion: "runde_beenden" });
  }

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      // Erste Antwort: Link fuer die Uebersicht merken, Bezeichnung ins Eingabefeld
      if (!ansicht) {
        if (!beispiel) leitungMerken(a.id, token);
        bezeichnung = a.bezeichnung;
      } else if (!bezeichnungAktiv) bezeichnung = a.bezeichnung;
      ansicht = a;
      if (qr === null) void qrLaden(teilnahmeLink(a.teilnahme, a.app_url));
      neueMeldungen(a);
      // Meldungen einer beendeten oder neuen Runde nicht mehr offen halten
      if (!a.runde?.laeuft && offen.length > 0) {
        offen = [];
        blinkenAus();
      }
    },
    () => {
      beendet = true;
      if (ansicht && !beispiel) leitungVergessen(ansicht.id);
    },
    (f) => (verbindung = f),
  );
  onDestroy(() => {
    verfolgung.stopp();
    blinkenAus();
    void audio?.close();
  });

  api
    .zeichen()
    .then((z) => {
      zeichen = z;
      auswahl ??= z.map((x) => x.nr);
    })
    .catch((e) => (meldung = fehlerText(e)));

  async function qrLaden(link: string): Promise<void> {
    try {
      qr = (await api.qr(link)).svg;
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

  // Bezeichnung (fuer die Sitzungs-Uebersicht): gespeichert beim Verlassen des Feldes oder mit Enter
  let bezeichnung = $state("");
  let bezeichnungAktiv = $state(false);

  async function bezeichnungSpeichern(): Promise<void> {
    bezeichnungAktiv = false;
    const neu = bezeichnung.trim();
    if (!ansicht || neu === ansicht.bezeichnung) return;
    await aktion({ aktion: "bezeichnung", bezeichnung: neu });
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
  const link = $derived(ansicht ? teilnahmeLink(ansicht.teilnahme, ansicht.app_url) : null);
  const wartende = $derived(ansicht?.teilnehmer.filter((t) => !t.karte).length ?? 0);
  const aktuelleMeldung = $derived(offen[0] ?? null);
  /** Teilnehmer, dessen Karte die Leitung ueber „Karte“ ansieht (ohne Meldung). */
  let angesehen = $state<number | null>(null);
  /** Karte im Fenster: die der aktuellen Meldung, sonst die angesehene. */
  const meldungsKarte = $derived.by(() => {
    const id = aktuelleMeldung?.teilnehmer ?? angesehen;
    return id === null ? null : (ansicht?.teilnehmer.find((t) => t.id === id) ?? null);
  });
  /** Karte ansehen ist nur sinnvoll, solange der Teilnehmer eine Karte in der laufenden Runde hat. */
  const ansichtOffen = $derived(
    !aktuelleMeldung && angesehen !== null && !!meldungsKarte?.karte && meldungsKarte.felder.length > 0,
  );
  const gezogenSet = $derived(new Set(runde?.gezogen ?? []));
  /** Gueltige Meldung: die vollstaendig markierte und gezogene Reihe. Sonst: eine gezogene,
   *  aber nicht vollstaendig markierte Reihe (falls es eine gibt). */
  const gewinnReihe = $derived(
    meldungsKarte && runde
      ? findeReihe(
          meldungsKarte.felder,
          runde.groesse,
          (i) => meldungsKarte.markierte.includes(i) && gezogenSet.has(meldungsKarte.felder[i] ?? -1),
        )
      : null,
  );
  const verpassteReihe = $derived(
    meldungsKarte && runde && !gewinnReihe
      ? findeReihe(meldungsKarte.felder, runde.groesse, (i) => gezogenSet.has(meldungsKarte.felder[i] ?? -1))
      : null,
  );
  const hervorgehoben = $derived(new Set((gewinnReihe ?? verpassteReihe)?.felder ?? []));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && ansichtOffen && (angesehen = null)} />

<main class="seite">
  <header class:nach={!!runde}>
    <h1>Bingo – Spielleitung</h1>
    {#if ansicht}
      <input
        class="bezeichnung"
        type="text"
        maxlength={MAX_BEZEICHNUNG}
        placeholder="Bezeichnung (optional)"
        title="Erscheint in der Übersicht der Spielsitzungen"
        aria-label="Bezeichnung der Spielsitzung"
        bind:value={bezeichnung}
        onfocus={() => (bezeichnungAktiv = true)}
        onblur={bezeichnungSpeichern}
        onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
      />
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
    <p class="hinweis info" class:nach={!!runde}>
      Diese Seite ist dein <strong>Leitungs-Link</strong> – als Lesezeichen speichern und nicht weitergeben. Wer ihn hat, leitet
      das Spiel.
    </p>
    <div class="spalten" class:nach={!!runde} data-tour="bingo-teilnehmer">
      <section class="box teilnahme">
        {#if link}<TeilnahmeLink {link} {qr} aufgeklappt={!!beispiel || !runde} />{/if}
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
                  {#if t.felder.length > 0}
                    <button onclick={() => (angesehen = t.id)} title="Karte von {t.name} mit Markierungen ansehen">Karte</button>
                  {/if}
                  <span class="muted" title="Zeichen der Karte, die schon gezogen wurden · davon richtig markiert">
                    {t.treffer} von {t.felder_anzahl} gezogen · {t.richtig} von {t.treffer} richtig markiert
                  </span>
                  {#if t.falsch > 0}<span class="marke warn">{t.falsch} falsch markiert</span>{/if}
                  {#if t.bingo_markiert}
                    <span class="marke ok" title="Eine Reihe ist vollständig richtig markiert – ein Bingo-Ruf wäre gültig">
                      Bingo markiert
                    </span>
                  {:else if t.gewonnen}
                    <span class="marke warn" title="Eine Reihe ist vollständig gezogen, aber nicht vollständig markiert">
                      Reihe gezogen, nicht markiert
                    </span>
                  {/if}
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
      <section class="box ziehung" class:gross data-tour="bingo-runde">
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
        {#if runde.gezogen.length > 0}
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
  {#if aktuelleMeldung || ansichtOffen}
    <div
      class="meldung-overlay"
      role={aktuelleMeldung ? "alertdialog" : "dialog"}
      aria-modal="true"
      aria-labelledby="meldung-titel"
      onclick={(e) => !aktuelleMeldung && e.target === e.currentTarget && (angesehen = null)}
    >
      <div class="meldung-fenster" data-tour="bingo-meldung" class:gueltig={aktuelleMeldung?.gueltig} class:ansicht={!aktuelleMeldung}>
        {#if aktuelleMeldung}
          <h2 id="meldung-titel">BINGO! {aktuelleMeldung.name}</h2>
          <p class="urteil">
            {aktuelleMeldung.gueltig ? "Gültig ✓" : "Nicht gültig ✗"}
            <span class="muted">nach {aktuelleMeldung.nach_ziehung} Ziehungen</span>
          </p>
        {:else if meldungsKarte}
          <h2 id="meldung-titel">Karte von {meldungsKarte.name}</h2>
          <p class="muted">
            {meldungsKarte.treffer} von {meldungsKarte.felder_anzahl} gezogen · {meldungsKarte.richtig} von
            {meldungsKarte.treffer} richtig markiert{meldungsKarte.falsch > 0 ? ` · ${meldungsKarte.falsch} falsch markiert` : ""}
          </p>
        {/if}
        {#if gewinnReihe}
          <p class="reihe ok">{aktuelleMeldung ? "Gewinnreihe" : "Gültige Bingo-Reihe"}: {gewinnReihe.name}</p>
        {:else if verpassteReihe}
          <p class="reihe warn">
            Keine Reihe ist vollständig markiert. {verpassteReihe.name} ist vollständig gezogen, aber nicht vollständig
            markiert.
          </p>
        {:else if aktuelleMeldung && !aktuelleMeldung.gueltig}
          <p class="muted">Keine Reihe ist vollständig markiert und gezogen.</p>
        {/if}
        {#if meldungsKarte && meldungsKarte.felder.length > 0 && runde}
          <div class="kontrolle" style:grid-template-columns="repeat({runde.groesse}, minmax(0, 1fr))">
            {#each meldungsKarte.felder as f, i (i)}
              {#if f === null}
                <div class="kfeld joker" class:reihe-feld={hervorgehoben.has(i)}>JOKER</div>
              {:else}
                <div
                  class="kfeld"
                  class:gezogen={gezogenSet.has(f)}
                  class:markiert={meldungsKarte.markierte.includes(i)}
                  class:uebersehen={gezogenSet.has(f) && !meldungsKarte.markierte.includes(i)}
                  class:falsch={!gezogenSet.has(f) && meldungsKarte.markierte.includes(i)}
                  class:reihe-feld={hervorgehoben.has(i)}
                  title={namen[f]?.name ?? ""}
                >
                  {#if namen[f]}<img src={namen[f].bild} alt={namen[f].name ?? ""} />{/if}
                </div>
              {/if}
            {/each}
          </div>
          <p class="legende muted">
            <span class="probe gezogen"></span> gezogen · <span class="probe markiert"></span> markiert ·
            <span class="probe uebersehen"></span> gezogen, nicht markiert · <span class="probe falsch"></span> markiert, nicht
            gezogen
          </p>
        {/if}
        {#if aktuelleMeldung}
          {#if offen.length > 1}<p class="muted">Weitere Meldungen: {offen.length - 1}</p>{/if}
          <div class="knoepfe">
            <button onclick={meldungSchliessen}>{offen.length > 1 ? "Nächste Meldung" : "Weiterspielen"}</button>
            <button class="primary" onclick={ausMeldungBeenden}>Runde beenden</button>
          </div>
        {:else}
          <div class="knoepfe">
            <!-- svelte-ignore a11y_autofocus -->
            <button class="primary" onclick={() => (angesehen = null)} autofocus>Schließen</button>
          </div>
        {/if}
      </div>
    </div>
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
  .bezeichnung {
    width: min(260px, 100%);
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
  /* Ab der ersten Runde steht das Spiel oben: die Hinweise je Teilnehmer aendern ihre Hoehe und
     wuerden es sonst beim Ziehen verschieben */
  .info.nach,
  .spalten.nach {
    order: 1;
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
  .aktuell strong {
    min-width: 0;
    hyphens: auto;
    overflow-wrap: anywhere;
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
  /* Bild und Name teilen sich die Hoehe, die Knoepfe und Listen uebrig lassen */
  .ziehung.gross .aktuell {
    flex: 1 1 0;
    min-height: 130px;
    flex-direction: column;
    justify-content: center;
    gap: 8px;
    font-size: clamp(22px, min(6vw, 8dvh), 72px);
    line-height: 1.15;
    text-align: center;
  }
  .ziehung.gross .aktuell img {
    flex: 1 1 0;
    min-height: 0;
    width: 100%;
    height: auto;
  }
  /* Platz fuer zwei Zeilen, damit das Bild bei jedem Namen gleich gross ist */
  .ziehung.gross .aktuell strong {
    min-height: 2.3em;
    display: grid;
    align-content: center;
  }
  .ziehung.gross .liste,
  .ziehung.gross ol {
    max-height: 18dvh;
    overflow: auto;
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
  /* Bingo-Meldung: ueber allem, auch ueber der Beamer-Ansicht */
  .meldung-overlay {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(10, 16, 24, 0.55);
    display: grid;
    place-items: center;
    padding: 12px;
  }
  .meldung-fenster {
    background: var(--panel);
    border-radius: 12px;
    border: 4px solid var(--danger);
    box-shadow: var(--shadow);
    padding: 20px;
    width: min(560px, 100%);
    max-height: calc(100dvh - 24px);
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    text-align: center;
  }
  .meldung-fenster.gueltig {
    border-color: var(--ok);
  }
  .meldung-fenster.ansicht {
    border-color: var(--accent);
  }
  .meldung-fenster.ansicht h2 {
    font-size: clamp(20px, 4vw, 28px);
    text-transform: none;
  }
  .meldung-fenster h2 {
    font-size: clamp(26px, 5vw, 40px);
    color: var(--accent);
  }
  .urteil {
    font-size: 22px;
    font-weight: 700;
    color: var(--danger);
  }
  .gueltig .urteil {
    color: var(--ok);
  }
  .kontrolle {
    /* Karte samt Text und Knoepfen passt ins Fenster */
    width: min(100%, max(200px, 100dvh - 380px));
    margin: 0 auto;
    display: grid;
    grid-auto-rows: auto;
    gap: 3px;
    background: var(--accent);
    padding: 3px;
    border-radius: 6px;
  }
  .kfeld {
    aspect-ratio: 1;
    min-width: 0;
    background: #fff;
    border-radius: 3px;
    position: relative;
    overflow: hidden;
    opacity: 0.4;
  }
  .kfeld.gezogen {
    opacity: 1;
    background: #e7f6ec;
  }
  /* Bild absolut in die Zelle einpassen: hohe Grafiken duerfen die Zeile nicht strecken */
  .kfeld img {
    position: absolute;
    inset: 6%;
    width: 88%;
    height: 88%;
    object-fit: contain;
  }
  .kfeld.uebersehen {
    outline: 4px dashed var(--warn);
    outline-offset: -4px;
  }
  /* Gewinnreihe bzw. verpasste Reihe: kraeftiger Rahmen, alle anderen Felder blasser */
  .kontrolle:has(.reihe-feld) .kfeld:not(.reihe-feld) {
    filter: grayscale(0.8);
  }
  .kfeld.reihe-feld {
    box-shadow: inset 0 0 0 5px var(--ok);
    z-index: 1;
  }
  .reihe {
    font-weight: 600;
    margin: 0;
  }
  .reihe.ok {
    color: var(--ok);
  }
  .reihe.warn {
    color: var(--warn);
  }
  .kfeld.falsch {
    opacity: 1;
    background: var(--danger-soft);
  }
  .kfeld.markiert::after {
    content: "";
    position: absolute;
    inset: 6%;
    border: 4px solid var(--danger);
    border-radius: 50%;
  }
  .kfeld.joker {
    display: grid;
    place-items: center;
    opacity: 1;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
  }
  .legende {
    font-size: 12px;
  }
  .probe {
    display: inline-block;
    width: 12px;
    height: 12px;
    vertical-align: middle;
    border-radius: 3px;
  }
  .probe.gezogen {
    background: #e7f6ec;
    border: 1px solid var(--ok);
  }
  .probe.markiert {
    border: 2px solid var(--danger);
    border-radius: 50%;
  }
  .probe.uebersehen {
    border: 2px dashed var(--warn);
  }
  .probe.falsch {
    background: var(--danger-soft);
    border: 1px solid var(--danger);
  }
  .meldung-fenster .knoepfe {
    display: flex;
    gap: 8px;
    justify-content: center;
    flex-wrap: wrap;
  }
  .meldung-fenster .knoepfe button {
    font-size: 17px;
    padding: 10px 18px;
  }
  @media (max-width: 760px) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
    header.nach {
      order: 2;
    }
    .ziehung:not(.gross) .aktuell {
      font-size: 19px;
    }
  }
  /* Zeilenumbrueche im Quelltext nicht anzeigen (global: white-space: pre-line) */
  .hinweis {
    white-space: normal;
  }
  @media (max-width: 760px) and (orientation: portrait) {
    .kontrolle {
      width: min(100%, max(200px, 100dvh - 450px));
    }
  }
  /* Handy quer: Karte links, Urteil und Knoepfe daneben */
  @media (orientation: landscape) and (max-height: 500px) {
    .meldung-fenster:has(.kontrolle) {
      width: min(860px, 100%);
      padding: 8px;
      display: grid;
      grid-template: repeat(6, auto) 1fr / auto minmax(0, 1fr);
      gap: 0 12px;
      font-size: 13px;
    }
    .meldung-fenster:has(.kontrolle) > * {
      grid-column: 2;
      margin: 0 0 6px;
    }
    .meldung-fenster:has(.kontrolle) > .kontrolle {
      grid-column: 1;
      grid-row: 1 / -1;
      width: calc(100dvh - 56px);
      align-self: start;
    }
    .meldung-fenster h2 {
      font-size: 22px;
    }
  }
</style>
