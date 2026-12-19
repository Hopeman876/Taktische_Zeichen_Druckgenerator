<script lang="ts">
  // Spielleitung: Teilnahme-Link/QR-Code, Teams, Runde starten, gewaehltes Zeichen zeigen (Name
  // eingeklappt), Treffer/Abgewehrt entscheiden. „Groß anzeigen“ ist die Beamer-Ansicht.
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
    type BingoZeichen,
  } from "../lib/bingo";
  import {
    anderes,
    endeText,
    gewaehltVon,
    lage,
    leitungApi,
    MAX_TEAMNAME,
    MIN_FELDER,
    SPALTEN_MAX,
    TEAM_FARBEN,
    TEAMS,
    ZEILEN_MAX,
    type Aktion,
    type LeitungAnsicht,
    type SchiffeLeitungApi,
    type Team,
  } from "../lib/schiffe";
  import Historie from "./Historie.svelte";
  import Punktestand from "./Punktestand.svelte";
  import Spielblatt from "./Spielblatt.svelte";

  let {
    token,
    beispiel,
    historieOffen = false,
  }: {
    token: string;
    /** Beispieldaten der Einfuehrungstour: nichts wird gespeichert. */
    beispiel?: SchiffeLeitungApi;
    /** Historie aufgeklappt zeigen (Tour). */
    historieOffen?: boolean;
  } = $props();

  // svelte-ignore state_referenced_locally
  const api = beispiel ?? leitungApi(token);
  let ansicht = $state<LeitungAnsicht | null>(null);
  let zeichen = $state<BingoZeichen[]>([]);
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  let qr = $state<string | null>(null);
  let kopiert = $state(false);
  let gross = $state(false);

  // Einstellungen der naechsten Runde (vorbelegt aus der Sitzung)
  let spalten = $state(0);
  let zeilen = $state(0);
  let ziel = $state(0);

  // Bezeichnung und Teamnamen: gespeichert beim Verlassen des Feldes oder mit Enter
  let bezeichnung = $state("");
  let teamNamen = $state<[string, string]>(["", ""]);
  let eingabeAktiv = $state(false);

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      if (!ansicht) {
        if (!beispiel) leitungMerken(a.id, token);
        spalten = a.einstellungen.spalten;
        zeilen = a.einstellungen.zeilen;
        ziel = a.einstellungen.ziel;
      }
      if (!ansicht || !eingabeAktiv) {
        bezeichnung = a.bezeichnung;
        teamNamen = [a.teams[0].name, a.teams[1].name];
      }
      ansicht = a;
      if (qr === null) void qrLaden(teilnahmeLink(a.teilnahme, a.app_url, "schiffe"));
    },
    () => {
      beendet = true;
      if (ansicht && !beispiel) leitungVergessen(ansicht.id);
    },
    (f) => (verbindung = f),
  );
  onDestroy(verfolgung.stopp);

  api
    .zeichen()
    .then((z) => (zeichen = z))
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

  function waehlen(feld: number): void {
    const r = ansicht?.runde;
    if (!r) return;
    void aktion(
      { aktion: "schiessen", feld },
      `Feld ${lage(feld, r.spalten)} für ${ansicht?.teams[r.am_zug].name} wählen?`,
    );
  }

  const runde = $derived(ansicht?.runde ?? null);
  const rundeLaeuft = $derived(runde?.laeuft ?? false);
  const offen = $derived(rundeLaeuft ? (runde?.offen ?? null) : null);
  const bilder = $derived(Object.fromEntries(zeichen.map((z) => [z.nr, z.bild])));
  const link = $derived(ansicht ? teilnahmeLink(ansicht.teilnahme, ansicht.app_url, "schiffe") : null);
  const linkLokal = $derived(link !== null && istLokal(link));
  const teams = $derived(ansicht?.teams ?? []);
  const felder = $derived(spalten * zeilen);
  const maxZiel = $derived(Math.floor(felder / 2));
  const startFehler = $derived.by(() => {
    if (!ansicht) return null;
    if (felder < MIN_FELDER) return `Das Blatt braucht mindestens ${MIN_FELDER} Felder.`;
    if (felder > ansicht.anzahl_zeichen) return `${felder} Felder brauchen ${felder} Zeichen, die Sitzung hat ${ansicht.anzahl_zeichen}.`;
    if (ziel < 1 || ziel > maxZiel) return `Bei ${felder} Feldern sind 1 bis ${maxZiel} Treffer zum Sieg möglich.`;
    return null;
  });
  /** Die letzte Entscheidung laesst sich aendern (laufende Runde oder nach den Regeln beendet). */
  const korrigierbar = $derived(!!runde && !offen && runde.schuesse.length > 0 && (runde.laeuft || runde.ende !== null));

  // Name des gewaehlten Zeichens: eingeklappt, und vor jedem neuen Zeichen wieder eingeklappt
  let nameOffen = $state(false);
  let nameFuer = $state<number | null>(null);
  $effect(() => {
    const id = offen?.id ?? null;
    if (id !== nameFuer) {
      nameFuer = id;
      nameOffen = false;
    }
  });
  const offenesZeichen = $derived(offen ? zeichen.find((z) => z.nr === offen.zeichen) : undefined);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && gross && (gross = false)} />

{#snippet aktuellesZeichen()}
  {#if offen}
    <div class="gewaehlt" style:--farbe={TEAM_FARBEN[offen.team]} data-tour="schiffe-zug">
      <p class="frage">
        <strong style:color={TEAM_FARBEN[offen.team]}>{teams[offen.team]?.name}</strong> hat <strong>{offen.lage}</strong> gewählt
        <span class="von">(von {gewaehltVon(offen)})</span> –
        <strong style:color={TEAM_FARBEN[anderes(offen.team)]}>{teams[anderes(offen.team)]?.name}</strong> benennt das Zeichen.
      </p>
      {#if offenesZeichen}<img src={offenesZeichen.bild} alt="Gewähltes Zeichen" />{/if}
      <details class="name" bind:open={nameOffen}>
        <summary>Name anzeigen</summary>
        <strong>{offen.name ?? offenesZeichen?.name ?? ""}</strong>
      </details>
      <div class="entscheidung" data-tour="schiffe-entscheiden">
        <button class="abwehr" onclick={() => aktion({ aktion: "entscheiden", treffer: false })} disabled={laeuft}>
          Richtig benannt – abgewehrt
        </button>
        <button class="treffer" onclick={() => aktion({ aktion: "entscheiden", treffer: true })} disabled={laeuft}>
          Nicht benannt – Treffer für {teams[offen.team]?.name}
        </button>
      </div>
      <button class="ghost klein" onclick={() => aktion({ aktion: "zuruecknehmen" }, `Auswahl ${offen?.lage} zurücknehmen?`)} disabled={laeuft}>
        Auswahl zurücknehmen (verklickt)
      </button>
    </div>
  {:else if runde && rundeLaeuft}
    <p class="am-zug" style:color={TEAM_FARBEN[runde.am_zug]}>
      {teams[runde.am_zug]?.name} wählt ein Feld …
    </p>
    <p class="muted klein">Hat das Team kein Gerät, kannst du das Feld auf dem Blatt für es anklicken.</p>
  {/if}
{/snippet}

<main class="seite">
  <header>
    <h1>Schiffe versenken – Spielleitung</h1>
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
            "Spielsitzung beenden? Alle Teams, Runden und der Spielstand werden gelöscht, der Link wird ungültig.",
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
        <h2>Teams</h2>
        <div class="teams">
          {#each TEAMS as t (t)}
            <div class="team" style:--farbe={TEAM_FARBEN[t]}>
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
              {#if ansicht.teams[t].mitglieder.length === 0}
                <p class="muted">Noch niemand.</p>
              {:else}
                <ul class="liste">
                  {#each ansicht.teams[t].mitglieder as m (m.id)}
                    <li>
                      <span class="name">{m.name}</span>
                      {#if m.uebernahme}
                        <span class="marke warn">will auf neues Gerät</span>
                        <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: m.id, erlauben: true })}>Erlauben</button>
                        <button onclick={() => aktion({ aktion: "uebernahme", teilnehmer: m.id, erlauben: false })}>Ablehnen</button>
                      {/if}
                      <span class="spacer"></span>
                      <button
                        class="ghost klein"
                        title="In {ansicht.teams[anderes(t)].name} setzen"
                        onclick={() => aktion({ aktion: "team", teilnehmer: m.id, team: anderes(t) as Team })}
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
              {/if}
            </div>
          {/each}
        </div>
        <p class="muted klein">{ansicht.teams[0].mitglieder.length + ansicht.teams[1].mitglieder.length}/{ansicht.max_teilnehmer} Teilnehmer</p>
      </section>
    </div>

    {#if runde}
      <section class="box runde">
        <div class="zeile">
          <h2>Runde {runde.nr} · {runde.spalten} × {runde.zeilen} · {runde.ziel} {runde.ziel === 1 ? "Treffer" : "Treffer"} zum Sieg</h2>
          <span class="spacer"></span>
          <button onclick={() => (gross = true)}>Groß anzeigen</button>
        </div>
        <Punktestand {runde} {teams} />
        {#if !rundeLaeuft}
          <div class="ergebnis">{endeText(runde.ende, teams)}</div>
        {/if}
        <div class="spiel">
          <div class="blatt-spalte">
            <Spielblatt {runde} {bilder} {teams} waehlbar={rundeLaeuft && !offen && !laeuft} {waehlen} />
          </div>
          <div class="aktuell">
            {@render aktuellesZeichen()}
            <div class="zeile">
              {#if korrigierbar}
                <button
                  onclick={() => aktion({ aktion: "korrigieren" }, "Letzte Entscheidung umkehren (Treffer ↔ abgewehrt)?")}
                  disabled={laeuft}
                >
                  Letzte Entscheidung ändern
                </button>
              {/if}
              {#if rundeLaeuft}
                <button onclick={() => aktion({ aktion: "runde_beenden" }, "Runde vorzeitig beenden? Sie zählt für kein Team.")} disabled={laeuft}>
                  Runde beenden
                </button>
              {/if}
            </div>
          </div>
        </div>
        <Historie schuesse={runde.schuesse} {teams} {bilder} offen={historieOffen} />
      </section>
    {/if}

    {#if !rundeLaeuft}
      <section class="box">
        <h2>{runde ? `Nächste Runde (${runde.nr + 1})` : "Erste Runde"}</h2>
        <p class="muted">
          {#if runde}
            Neue Zeichen aus dem Vorrat (zuerst die, die noch nicht dran waren). {runde.ende?.art === "sieg"
              ? `${teams[anderes(runde.ende.team)]?.name} hat verloren und beginnt.`
              : `${teams[anderes(runde.beginner)]?.name} beginnt.`}
          {:else}
            Ein zufällig gewähltes Team beginnt.
          {/if}
        </p>
        <div class="zeile">
          <label>Spalten <input type="number" min="1" max={SPALTEN_MAX} bind:value={spalten} /></label>
          <label>Zeilen <input type="number" min="1" max={ZEILEN_MAX} bind:value={zeilen} /></label>
          <label>Treffer zum Sieg <input type="number" min="1" max={maxZiel} bind:value={ziel} /></label>
          <span class="muted">{felder} Felder · {ansicht.anzahl_zeichen} Zeichen im Vorrat</span>
        </div>
        {#if startFehler}<p class="hinweis">{startFehler}</p>{/if}
        <div class="zeile">
          <button
            class="primary gross-knopf"
            disabled={laeuft || startFehler !== null}
            onclick={() => aktion({ aktion: "starten", spalten, zeilen, ziel })}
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
      <strong>Schiffe versenken · Runde {runde.nr}</strong>
      <span class="spacer"></span>
      <button onclick={() => (gross = false)}>Normale Ansicht</button>
    </div>
    <Punktestand {runde} {teams} />
    {#if offen}
      <div class="beamer-zeichen">{@render aktuellesZeichen()}</div>
    {:else}
      {#if !rundeLaeuft}<div class="ergebnis">{endeText(runde.ende, teams)}</div>{/if}
      <div class="beamer-blatt">
        <Spielblatt {runde} {bilder} {teams} waehlbar={rundeLaeuft && !laeuft} {waehlen} />
      </div>
      {#if rundeLaeuft}<p class="am-zug" style:color={TEAM_FARBEN[runde.am_zug]}>{teams[runde.am_zug]?.name} wählt ein Feld …</p>{/if}
    {/if}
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
    color: var(--farbe);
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
    grid-template-columns: minmax(0, 3fr) minmax(260px, 2fr);
    gap: 14px;
    align-items: start;
  }
  .blatt-spalte {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .aktuell {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .gewaehlt {
    border: 3px solid var(--farbe);
    border-radius: 10px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    text-align: center;
  }
  .gewaehlt img {
    width: min(260px, 100%);
    aspect-ratio: 1;
    object-fit: contain;
    background: #fff;
    border-radius: 8px;
  }
  .frage {
    margin: 0;
  }
  .von {
    color: var(--muted);
    font-weight: normal;
  }
  .name summary {
    cursor: pointer;
    color: var(--muted);
  }
  .name strong {
    display: block;
    font-size: 20px;
    margin-top: 4px;
  }
  .entscheidung {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    width: 100%;
  }
  .entscheidung button {
    font-size: 16px;
    padding: 10px;
    white-space: normal;
    font-weight: 600;
  }
  .abwehr {
    color: var(--ok);
    border-color: var(--ok);
  }
  .treffer {
    color: var(--danger);
    border-color: var(--danger);
  }
  .am-zug {
    font-size: 20px;
    font-weight: 700;
    margin: 0;
  }
  .ergebnis {
    background: color-mix(in srgb, var(--ok) 14%, var(--panel));
    color: var(--ok);
    border-radius: var(--radius);
    padding: 10px 12px;
    font-size: 18px;
    font-weight: 700;
  }
  .gross-knopf {
    font-size: 18px;
    padding: 10px 18px;
  }
  label input {
    width: 5em;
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
  .beamer-blatt {
    width: min(100%, calc((100dvh - 260px) * 2));
    margin: 0 auto;
  }
  .beamer-zeichen {
    width: min(720px, 100%);
    margin: 0 auto;
  }
  .beamer-zeichen .gewaehlt img,
  .beamer :global(.gewaehlt img) {
    width: min(50vh, 80vw);
  }
  .beamer .frage {
    font-size: clamp(18px, 2.5vw, 28px);
  }
  @media (max-width: 900px) {
    .spiel {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (max-width: 760px) {
    .spalten,
    .teams {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
