<script lang="ts">
  // Spielleitung: Teilnahme-Link/QR-Code, Mitspieler oder Teams, Runde starten. Die Leitung sieht
  // dasselbe Feld wie alle und kann Karten auf Zuruf aufdecken. „Groß anzeigen“ ist die Beamer-Ansicht.
  import { onDestroy } from "svelte";
  import {
    fehlerText,
    folgen,
    istLokal,
    kopieren,
    leitungMerken,
    leitungVergessen,
    MAX_BEZEICHNUNG,
    teilnahmeLink,
  } from "../lib/bingo";
  import {
    leitungApi,
    MODI,
    motiveNachNummer,
    PAARE_MAX,
    PAARE_MIN,
    parteiName,
    SEKUNDEN_MAX,
    SEKUNDEN_MIN,
    teamFarbe,
    VIELE_MITSPIELER,
    type Aktion,
    type LeitungAnsicht,
    type MemoryLeitungApi,
    type MemoryModus,
    type Motive,
  } from "../lib/memory";
  import { MAX_TEAMNAME } from "../lib/schiffe";
  import Aufgedeckt from "./Aufgedeckt.svelte";
  import Gefunden from "./Gefunden.svelte";
  import Rangliste from "./Rangliste.svelte";
  import Spielfeld from "./Spielfeld.svelte";

  let {
    token,
    beispiel,
  }: {
    token: string;
    /** Beispieldaten der Einfuehrungstour: nichts wird gespeichert. */
    beispiel?: MemoryLeitungApi;
  } = $props();

  const TEAMS: (0 | 1)[] = [0, 1];

  // svelte-ignore state_referenced_locally
  const api = beispiel ?? leitungApi(token);
  let ansicht = $state<LeitungAnsicht | null>(null);
  let motive = $state<Motive>({});
  /** Runde, zu der die Motive gehoeren. */
  let motiveNr: number | null = null;
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  let qr = $state<string | null>(null);
  let kopiert = $state(false);
  let gross = $state(false);

  // Einstellungen der naechsten Runde (vorbelegt aus der Sitzung)
  let paare = $state(0);
  let sekunden = $state(0);
  let bilder = $state(true);

  // Bezeichnung und Teamnamen: gespeichert beim Verlassen des Feldes oder mit Enter
  let bezeichnung = $state("");
  let teamNamen = $state<[string, string]>(["", ""]);
  let eingabeAktiv = $state(false);

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      if (!ansicht) {
        if (!beispiel) leitungMerken(a.id, token);
        paare = a.einstellungen.paare;
        sekunden = a.einstellungen.sekunden;
        bilder = a.einstellungen.bilder;
      }
      if (!ansicht || !eingabeAktiv) {
        bezeichnung = a.bezeichnung;
        teamNamen = [a.teams[0].name, a.teams[1].name];
      }
      ansicht = a;
      if (qr === null) void qrLaden(teilnahmeLink(a.teilnahme, a.app_url, "memory"));
      if (a.runde && a.runde.nr !== motiveNr) void motiveLaden(a.runde.nr);
    },
    () => {
      beendet = true;
      if (ansicht && !beispiel) leitungVergessen(ansicht.id);
    },
    (f) => (verbindung = f),
  );
  onDestroy(verfolgung.stopp);

  async function motiveLaden(nr: number): Promise<void> {
    motiveNr = nr;
    try {
      motive = motiveNachNummer(await api.motive());
    } catch (e) {
      motiveNr = null;
      meldung = fehlerText(e);
    }
  }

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

  async function bezeichnungSpeichern(): Promise<void> {
    eingabeAktiv = false;
    const neu = bezeichnung.trim();
    if (!ansicht || neu === ansicht.bezeichnung) return;
    await aktion({ aktion: "bezeichnung", bezeichnung: neu });
  }

  async function teamsSpeichern(): Promise<void> {
    eingabeAktiv = false;
    if (!ansicht) return;
    const neu: [string, string] = [teamNamen[0].trim(), teamNamen[1].trim()];
    if (neu[0] === ansicht.teams[0].name && neu[1] === ansicht.teams[1].name) return;
    await aktion({ aktion: "teams", namen: neu });
  }

  /** Anzeigedauer von „Kopiert ✓“. */
  const KOPIERT_MS = 2000;

  async function linkKopieren(): Promise<void> {
    if (!link) return;
    if (await kopieren(link)) {
      kopiert = true;
      setTimeout(() => (kopiert = false), KOPIERT_MS);
    } else {
      meldung = "Kopieren nicht möglich – bitte den Link markieren und kopieren.";
    }
  }

  const starten = (): void => void aktion({ aktion: "starten", paare, sekunden, bilder });
  const aufdecken = (karte: number): void => void aktion({ aktion: "aufdecken", karte });

  const runde = $derived(ansicht?.runde ?? null);
  const rundeLaeuft = $derived(runde?.laeuft ?? false);
  const waehlbar = $derived(rundeLaeuft && !runde?.wartet && !laeuft);
  const mitTeams = $derived(ansicht?.modus === "teams");
  const link = $derived(ansicht ? teilnahmeLink(ansicht.teilnahme, ansicht.app_url, "memory") : null);
  const linkLokal = $derived(link !== null && istLokal(link));
  const maxPaare = $derived(Math.min(PAARE_MAX, ansicht?.anzahl_zeichen ?? PAARE_MAX));
  const startFehler = $derived.by(() => {
    if (!ansicht) return null;
    if (!mitTeams && ansicht.teilnehmer.length === 0) return "Es ist noch niemand beigetreten.";
    if (!Number.isInteger(paare) || paare < PAARE_MIN || paare > maxPaare) return `Es sind ${PAARE_MIN} bis ${maxPaare} Paare möglich.`;
    if (!Number.isInteger(sekunden) || sekunden < SEKUNDEN_MIN || sekunden > SEKUNDEN_MAX)
      return `Karten bleiben ${SEKUNDEN_MIN} bis ${SEKUNDEN_MAX} Sekunden offen.`;
    return null;
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && gross && (gross = false)} />

{#snippet zugKnoepfe()}
  {#if runde && rundeLaeuft}
    <button
      class="zug"
      onclick={() =>
        aktion({ aktion: "weiter" }, runde.wartet ? null : `${parteiName(runde, runde.am_zug)} überspringen? Offene Karten werden verdeckt.`)}
      disabled={laeuft}
    >
      {runde.wartet ? "Jetzt verdecken" : "Überspringen"}
    </button>
  {/if}
{/snippet}

{#snippet mitgliedKnoepfe(t: { id: number; name: string; uebernahme: boolean })}
  {#if t.uebernahme}
    <span class="marke warn">will auf neues Gerät</span>
    <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: t.id, erlauben: true })}>Erlauben</button>
    <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: t.id, erlauben: false })}>Ablehnen</button>
  {/if}
{/snippet}

<main class="seite">
  <header>
    <h1>Memory – Spielleitung</h1>
    {#if ansicht}
      <input
        class="bezeichnung"
        type="text"
        maxlength={MAX_BEZEICHNUNG}
        placeholder="Bezeichnung (optional)"
        title="Erscheint in der Übersicht der Spielsitzungen"
        aria-label="Bezeichnung der Spielsitzung"
        bind:value={bezeichnung}
        onfocus={() => (eingabeAktiv = true)}
        onblur={bezeichnungSpeichern}
        onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
      />
      <span class="spacer"></span>
      <button
        class="gefahr"
        onclick={() =>
          aktion(
            { aktion: "sitzung_beenden" },
            "Spielsitzung beenden? Alle Mitspieler, Runden und der Spielstand werden gelöscht, der Link wird ungültig. Hinterlegte Bilder bleiben erhalten.",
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
      <section class="box" data-tour="memory-teilnahme">
        <h2>Teilnahme-Link</h2>
        {#if qr}<div class="qr" aria-label="QR-Code des Teilnahme-Links">{@html qr}</div>{/if}
        <textarea class="link" readonly rows="3" value={link} aria-label="Teilnahme-Link" onfocus={(e) => e.currentTarget.select()}></textarea>
        <button onclick={linkKopieren}>{kopiert ? "Kopiert ✓" : "Link kopieren"}</button>
        {#if linkLokal}
          <p class="hinweis">
            Der Link enthält eine Adresse aus dem lokalen Netz und funktioniert nur im selben WLAN. Für Teilnehmer
            von außen in der Konfiguration <code>APP_URL</code> auf die öffentliche Adresse setzen.
          </p>
        {/if}
      </section>

      <section class="box">
        <div class="zeile">
          <h2>{mitTeams ? "Teams" : "Mitspieler"}</h2>
          <span class="muted">{ansicht.teilnehmer.length}/{ansicht.max_teilnehmer}</span>
          <span class="spacer"></span>
          <select
            aria-label="Spielweise"
            value={ansicht.modus}
            disabled={rundeLaeuft || laeuft}
            title={rundeLaeuft ? "Zwischen zwei Runden änderbar" : null}
            onchange={(e) => aktion({ aktion: "modus", modus: e.currentTarget.value as MemoryModus })}
          >
            {#each MODI as m (m.id)}<option value={m.id} title={m.text}>{m.label}</option>{/each}
          </select>
        </div>
        {#if mitTeams}
          <div class="teams">
            {#each TEAMS as t (t)}
              {@const mitglieder = ansicht.teilnehmer.filter((x) => x.team === t)}
              <div class="team" style:--farbe={teamFarbe(t)}>
                <input
                  class="teamname"
                  type="text"
                  maxlength={MAX_TEAMNAME}
                  aria-label="Name von Team {t + 1}"
                  bind:value={teamNamen[t]}
                  onfocus={() => (eingabeAktiv = true)}
                  onblur={teamsSpeichern}
                  onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                />
                <span class="muted klein">{ansicht.teams[t].siege} {ansicht.teams[t].siege === 1 ? "Runde" : "Runden"} gewonnen</span>
                {#if mitglieder.length === 0}<p class="muted">Noch niemand.</p>{/if}
                <ul class="liste">
                  {#each mitglieder as m (m.id)}
                    <li>
                      <span class="name">{m.name}</span>
                      {@render mitgliedKnoepfe(m)}
                      <span class="spacer"></span>
                      <button
                        class="ghost klein"
                        title="In {ansicht.teams[t === 0 ? 1 : 0].name} setzen"
                        aria-label="{m.name} in {ansicht.teams[t === 0 ? 1 : 0].name} setzen"
                        onclick={() => aktion({ aktion: "team", teilnehmer: m.id, team: t === 0 ? 1 : 0 })}
                      >
                        {t === 0 ? "→" : "←"}
                      </button>
                      <button
                        class="ghost icon"
                        aria-label="{m.name} entfernen"
                        onclick={() => aktion({ aktion: "entfernen", teilnehmer: m.id }, `„${m.name}“ entfernen?`)}>✕</button
                      >
                    </li>
                  {/each}
                </ul>
              </div>
            {/each}
          </div>
        {:else}
          {#if ansicht.teilnehmer.length === 0}<p class="muted">Noch niemand beigetreten.</p>{/if}
          <ul class="liste">
            {#each ansicht.teilnehmer as t (t.id)}
              <li>
                <span class="name">{t.name}</span>
                {#if t.siege > 0}<span class="marke">{t.siege} {t.siege === 1 ? "Runde" : "Runden"} gewonnen</span>{/if}
                {#if rundeLaeuft && !runde?.parteien.some((p) => p.id === t.id)}<span class="marke">ab nächster Runde</span>{/if}
                {@render mitgliedKnoepfe(t)}
                <span class="spacer"></span>
                <button
                  class="ghost icon"
                  aria-label="{t.name} entfernen"
                  onclick={() => aktion({ aktion: "entfernen", teilnehmer: t.id }, `„${t.name}“ entfernen?`)}>✕</button
                >
              </li>
            {/each}
          </ul>
          {#if ansicht.teilnehmer.length > VIELE_MITSPIELER}
            <p class="muted klein">Bei so vielen Mitspielern dauert es lange, bis jeder drankommt. Mit „Zwei Teams“ geht es schneller.</p>
          {/if}
        {/if}
      </section>
    </div>

    {#if runde}
      <section class="box" data-tour="memory-runde">
        <div class="zeile">
          <h2>Runde {runde.nr} · {runde.karten.length / 2} Paare · {runde.zuege} {runde.zuege === 1 ? "Zug" : "Züge"}</h2>
          <span class="spacer"></span>
          <!-- Nach der Runde gesperrt statt ausgeblendet, damit das Feld am Handy nicht springt -->
          {#if rundeLaeuft}{@render zugKnoepfe()}{:else}<button class="zug" disabled>Überspringen</button>{/if}
          <button
            onclick={() => aktion({ aktion: "runde_beenden" }, "Runde vorzeitig beenden? Sie zählt dann für niemanden.")}
            disabled={laeuft || !rundeLaeuft}
          >
            Runde beenden
          </button>
          <button onclick={() => (gross = true)}>Groß anzeigen</button>
        </div>
        <Rangliste {runde} />
        <div class="spiel">
          <Spielfeld {runde} {motive} {waehlbar} {aufdecken} fenster />
          <div class="neben">
            <Aufgedeckt {runde} {motive} />
            <p class="muted klein">Ohne Handy sagt ihr die Nummer an, und die Spielleitung klickt die Karte hier an.</p>
          </div>
        </div>
        <Gefunden {runde} {motive} />
      </section>
    {/if}

    {#if !rundeLaeuft}
      <section class="box" data-tour="memory-start">
        <h2>{runde ? `Nächste Runde (${runde.nr + 1})` : "Erste Runde"}</h2>
        <p class="muted">
          {runde
            ? "Neue Zeichen aus dem Vorrat (zuerst die, die noch nicht dran waren). Es beginnt der Nächste in der Reihe."
            : "Wer beginnt, wird ausgelost. Danach geht es reihum."}
        </p>
        <div class="zeile">
          <label>Paare <input type="number" min={PAARE_MIN} max={maxPaare} bind:value={paare} /></label>
          <label title="So lange bleiben zwei Karten offen, die nicht zusammenpassen">
            Karten offen (Sekunden) <input type="number" min={SEKUNDEN_MIN} max={SEKUNDEN_MAX} bind:value={sekunden} />
          </label>
          <span class="muted">{2 * (paare || 0)} Karten · {ansicht.anzahl_zeichen} Zeichen im Vorrat</span>
        </div>
        {#if ansicht.anzahl_bilder > 0}
          <label class="haken">
            <input type="checkbox" bind:checked={bilder} />
            Hinterlegte Bilder statt der Namen zeigen ({ansicht.anzahl_bilder} von {ansicht.anzahl_zeichen} Zeichen haben ein Bild)
          </label>
        {/if}
        {#if startFehler}<p class="hinweis">{startFehler}</p>{/if}
        <div class="zeile">
          <button
            class="primary gross-knopf"
            disabled={laeuft || startFehler !== null}
            onclick={starten}
          >
            Runde starten
          </button>
        </div>
      </section>
    {/if}
  {/if}
</main>

{#if gross && runde}
  <div class="beamer" role="dialog" aria-modal="true" aria-label="Beamer-Ansicht">
    <div class="zeile">
      <strong>Memory · Runde {runde.nr}</strong>
      <span class="spacer"></span>
      {@render zugKnoepfe()}
      {#if !rundeLaeuft}
        <button class="primary" disabled={laeuft || startFehler !== null} onclick={starten}>Nächste Runde</button>
      {/if}
      <button onclick={() => (gross = false)}>Normale Ansicht</button>
    </div>
    {#if meldung}<div class="hinweis fehler">{meldung}</div>{/if}
    <div class="beamer-spiel">
      <Spielfeld {runde} {motive} {waehlbar} {aufdecken} />
      <div class="beamer-neben">
        <Aufgedeckt {runde} {motive} />
        <Rangliste {runde} />
      </div>
    </div>
  </div>
{/if}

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
    width: 100%;
    resize: none;
    border: 1px solid var(--border);
    font-family: ui-monospace, monospace;
    overflow-wrap: anywhere;
    font-size: 12px;
    background: var(--panel-2);
    padding: 6px;
    border-radius: var(--radius);
  }
  .bezeichnung {
    width: min(260px, 100%);
  }
  .gefahr {
    color: var(--danger);
  }
  .teams {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }
  .team {
    border-left: 6px solid var(--farbe);
    padding-left: 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .teamname {
    font-weight: 700;
    width: 100%;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .liste li {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    padding: 2px 0;
    border-bottom: 1px solid var(--border);
  }
  .name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .marke {
    font-size: 12px;
    padding: 1px 8px;
    border-radius: 10px;
    background: var(--panel-2);
    border: 1px solid var(--border);
  }
  .marke.warn {
    color: var(--warn);
    background: var(--warn-soft);
  }
  .klein {
    font-size: 12px;
  }
  .spiel {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(300px, 3fr);
    gap: 14px;
    align-items: start;
    --karte: clamp(84px, 8vw, 110px);
  }
  .neben {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  /* „Überspringen“ und „Jetzt verdecken“ gleich breit, damit die Zeile nicht umbricht */
  .zug {
    min-width: 10em;
  }
  .gross-knopf {
    font-size: 18px;
    padding: 10px 18px;
  }
  label input[type="number"] {
    width: 5em;
  }
  .haken {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  /* Beamer: bildschirmfuellend ueber allem anderen */
  .beamer {
    position: fixed;
    inset: 0;
    z-index: 20;
    background: var(--bg);
    overflow: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  /* Am grossen Touchbildschirm auch mit dem Finger gut zu treffen */
  .beamer > .zeile button {
    min-height: 44px;
    padding-inline: 18px;
  }
  .beamer-spiel {
    display: grid;
    grid-template-columns: minmax(0, 7fr) minmax(340px, 3fr);
    gap: 20px;
    align-items: start;
    --karte: clamp(96px, 8.5vw, 220px);
    --schrift: clamp(16px, 1.3vw, 30px);
  }
  .beamer-neben {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  @media (max-width: 900px) and (orientation: landscape) {
    .beamer-spiel {
      grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
      --karte: clamp(60px, 11vw, 100px);
      --schrift: 14px;
    }
  }
  @media (max-width: 900px) and (orientation: portrait) {
    .spiel,
    .beamer-spiel {
      grid-template-columns: minmax(0, 1fr);
      --karte: clamp(84px, 25vw, 150px);
      --schrift: clamp(15px, 2.4vw, 20px);
    }
    /* Aufgedeckte Karten zuerst, das Feld darunter (wie bei den Mitspielern) */
    .neben,
    .beamer-neben {
      order: -1;
    }
  }
  @media (max-width: 760px) and (orientation: portrait) {
    .beamer > .zeile strong {
      flex-basis: 100%;
    }
    .beamer > .zeile .spacer {
      display: none;
    }
    .beamer > .zeile button {
      flex: 1;
    }
  }
  @media (max-width: 760px) {
    .beamer {
      padding: 12px;
      gap: 10px;
    }
    .beamer-spiel,
    .beamer-neben {
      gap: 10px;
    }
    .spalten,
    .teams {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
