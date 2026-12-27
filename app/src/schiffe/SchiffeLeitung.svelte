<script lang="ts">
  // Spielleitung: Teilnahme-Link/QR-Code, Teams, Runde starten, gewaehltes Zeichen zeigen (Name
  // eingeklappt), Treffer/Abgewehrt entscheiden. „Groß anzeigen“ ist die Beamer-Ansicht.
  import { onDestroy } from "svelte";
  import TeilnahmeLink from "../components/TeilnahmeLink.svelte";
  import {
    fehlerText,
    folgen,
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

{#snippet standText()}
  {#if runde && rundeLaeuft}
    <p class="am-zug" style:color={TEAM_FARBEN[runde.am_zug]}>{teams[runde.am_zug]?.name} wählt ein Feld …</p>
  {:else if runde}
    <p class="am-zug ende">{endeText(runde.ende, teams)}</p>
  {/if}
{/snippet}

<!-- Immer gleich aufgebaut (ohne gewaehltes Feld mit gesperrten Knoepfen), damit die Seite beim
     Waehlen, Entscheiden und am Rundenende nicht springt -->
{#snippet aktuellesZeichen()}
  {#if runde}
    {@const zugTeam = offen?.team ?? runde.am_zug}
    <div class="gewaehlt" class:wartet={!offen} style:--farbe={TEAM_FARBEN[zugTeam]} data-tour="schiffe-zug">
      <div class="frage">
        {#if offen}
          <p>
            <strong style:color={TEAM_FARBEN[offen.team]}>{teams[offen.team]?.name}</strong> hat <strong>{offen.lage}</strong> gewählt
            <span class="von">(von {gewaehltVon(offen)})</span> –
            <strong style:color={TEAM_FARBEN[anderes(offen.team)]}>{teams[anderes(offen.team)]?.name}</strong> benennt das Zeichen.
          </p>
        {:else}
          {@render standText()}
        {/if}
      </div>
      {#if offenesZeichen}
        <img class="motiv" src={offenesZeichen.bild} alt="Gewähltes Zeichen" />
      {:else}
        <div class="motiv leer muted klein">
          {#if rundeLaeuft}Hat das Team kein Gerät, kannst du das Feld auf dem Blatt für es anklicken.{/if}
        </div>
      {/if}
      <details class="name" class:unsichtbar={!offen} bind:open={nameOffen}>
        <summary>Name anzeigen</summary>
        <strong>{offen?.name ?? offenesZeichen?.name ?? ""}</strong>
      </details>
      <div class="entscheidung" data-tour="schiffe-entscheiden">
        <button class="abwehr" onclick={() => aktion({ aktion: "entscheiden", treffer: false })} disabled={laeuft || !offen}>
          Richtig benannt – abgewehrt
        </button>
        <button class="treffer" onclick={() => aktion({ aktion: "entscheiden", treffer: true })} disabled={laeuft || !offen}>
          Nicht benannt – Treffer für {teams[zugTeam]?.name}
        </button>
      </div>
      <button
        class="ghost klein zurueck"
        class:unsichtbar={!offen}
        onclick={() => aktion({ aktion: "zuruecknehmen" }, `Auswahl ${offen?.lage} zurücknehmen?`)}
        disabled={laeuft || !offen}
      >
        Auswahl zurücknehmen (verklickt)
      </button>
    </div>
  {/if}
{/snippet}

<main class="seite">
  <header class:nach={!!runde}>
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
    <p class="hinweis info" class:nach={!!runde}>
      Diese Seite ist dein <strong>Leitungs-Link</strong> – als Lesezeichen speichern und nicht weitergeben. Wer ihn hat, leitet
      das Spiel.
    </p>
    <div class="spalten" class:nach={!!runde}>
      <section class="box teilnahme">
        {#if link}<TeilnahmeLink {link} {qr} aufgeklappt={!!beispiel || !runde} />{/if}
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
        <div class="spiel" class:offen={!!offen}>
          <div class="blatt-spalte">
            <!-- Nur schmal: dort steht der Kasten daneben an derselben Stelle wie das Blatt -->
            <div class="stand-schmal">{@render standText()}</div>
            <Spielblatt {runde} {bilder} {teams} waehlbar={rundeLaeuft && !offen && !laeuft} {waehlen} />
          </div>
          <div class="aktuell">{@render aktuellesZeichen()}</div>
        </div>
        <div class="zeile">
          <button
            onclick={() => aktion({ aktion: "korrigieren" }, "Letzte Entscheidung umkehren (Treffer ↔ abgewehrt)?")}
            disabled={laeuft || !korrigierbar}
          >
            Letzte Entscheidung ändern
          </button>
          <button
            onclick={() => aktion({ aktion: "runde_beenden" }, "Runde vorzeitig beenden? Sie zählt für kein Team.")}
            disabled={laeuft || !rundeLaeuft}
          >
            Runde beenden
          </button>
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
  <div class="beamer" class:offen={!!offen} role="dialog" aria-modal="true" aria-label="Beamer-Ansicht">
    <div class="zeile">
      <strong>Schiffe versenken · Runde {runde.nr}</strong>
      <span class="spacer"></span>
      <button onclick={() => (gross = false)}>Normale Ansicht</button>
    </div>
    <Punktestand {runde} {teams} />
    {#if offen}
      <div class="beamer-zeichen">{@render aktuellesZeichen()}</div>
    {:else}
      {@render standText()}
      <div class="beamer-blatt">
        <Spielblatt {runde} {bilder} {teams} waehlbar={rundeLaeuft && !laeuft} {waehlen} />
      </div>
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
  .stand-schmal {
    display: none;
    text-align: center;
  }
  .runde {
    --blatt-rest: 285px;
  }
  /* `--bild`: Kantenlaenge des Zeichens, so gewaehlt, dass auch die Knoepfe ins Fenster passen */
  .gewaehlt {
    --bild: clamp(110px, 100dvh - 550px, 340px);
    border: 3px solid var(--farbe);
    border-radius: 10px;
    padding: 12px;
    display: grid;
    grid-template: "frage" auto "bild" auto "name" auto "knoepfe" auto "zurueck" auto / minmax(0, 1fr);
    justify-items: center;
    gap: 8px;
    text-align: center;
  }
  .gewaehlt.wartet {
    border-color: var(--border);
  }
  .motiv {
    grid-area: bild;
    width: min(var(--bild), 100%);
    aspect-ratio: 1;
    object-fit: contain;
    background: #fff;
    border-radius: 8px;
  }
  .motiv.leer {
    display: grid;
    place-items: center;
    padding: 16px;
    background: var(--panel-2);
  }
  /* Platz fuer drei Zeilen, auch wenn der Text kuerzer ist */
  .frage {
    grid-area: frage;
    min-height: 4.5em;
    display: grid;
    align-content: center;
  }
  .frage p {
    margin: 0;
  }
  .unsichtbar {
    visibility: hidden;
  }
  .von {
    color: var(--muted);
    font-weight: normal;
  }
  .zurueck {
    grid-area: zurueck;
  }
  details.name {
    grid-area: name;
    /* Platz fuer den aufgeklappten Namen */
    min-height: 54px;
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
    grid-area: knoepfe;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
    width: 100%;
  }
  .entscheidung button {
    font-size: 15px;
    padding: 8px;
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
  .am-zug.ende {
    color: var(--ok);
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
  .beamer .am-zug {
    text-align: center;
  }
  .beamer-blatt {
    --blatt-rest: 230px;
  }
  .beamer .gewaehlt {
    --bild: min(100dvh - 168px, 56vw);
    grid-template: "bild frage" auto "bild name" auto "bild knoepfe" auto "bild zurueck" 1fr / var(--bild) minmax(0, 1fr);
    column-gap: 24px;
    align-content: start;
    padding: 12px;
  }
  .beamer .frage {
    font-size: clamp(17px, 2.2vw, 34px);
  }
  .beamer details.name {
    font-size: 18px;
    min-height: 72px;
  }
  .beamer .name strong {
    font-size: clamp(20px, 2vw, 32px);
  }
  .beamer .entscheidung button {
    font-size: clamp(15px, 1.4vw, 24px);
    padding-block: clamp(8px, 1.4vh, 18px);
  }
  /* Seite passt nicht nebeneinander: Blatt und Kasten teilen sich denselben Platz, sichtbar ist,
     was gerade gebraucht wird. So passt beides ins Fenster, und nichts verschiebt sich. */
  @media ((max-width: 900px) and (orientation: portrait)) or (max-height: 500px) {
    .spiel {
      grid-template-columns: minmax(0, 1fr);
    }
    .blatt-spalte,
    .aktuell {
      grid-area: 1 / 1;
    }
    .spiel.offen .blatt-spalte,
    .spiel:not(.offen) .aktuell {
      visibility: hidden;
    }
    .stand-schmal {
      display: block;
    }
  }
  @media (max-width: 900px) and (orientation: portrait) {
    .runde {
      --blatt-rest: 365px;
    }
    /* Platz fuer zwei Zeilen, damit das Blatt am Rundenende nicht springt */
    .stand-schmal {
      min-height: 2.6em;
      display: grid;
      align-content: center;
      font-size: 17px;
    }
    .stand-schmal .am-zug {
      font-size: inherit;
    }
    .gewaehlt {
      --bild: clamp(90px, 100dvh - 520px, 260px);
    }
    .beamer-blatt {
      --blatt-rest: 290px;
    }
    .beamer .gewaehlt {
      --bild: min(100dvh - 470px, 100%);
      grid-template: "frage" auto "bild" auto "name" auto "knoepfe" auto "zurueck" auto / minmax(0, 1fr);
    }
  }
  /* Niedriges Fenster (Handy quer, kleiner Laptop): Zeichen neben dem Text */
  @media (max-height: 700px) and (orientation: landscape) {
    .runde .gewaehlt {
      --bild: clamp(90px, 14vw, 170px);
      grid-template: "bild frage" auto "bild name" auto "knoepfe knoepfe" auto "zurueck zurueck" auto / var(--bild) minmax(0, 1fr);
      padding: 8px;
      gap: 6px 10px;
    }
  }
  /* Handy quer: jede Zeile zaehlt */
  @media (max-height: 500px) {
    header.nach {
      order: 2;
    }
    .runde {
      --blatt-rest: 165px;
      padding: 8px;
      gap: 6px;
    }
    .runde .am-zug,
    .beamer .am-zug {
      font-size: 16px;
    }
    .runde .gewaehlt,
    .beamer .gewaehlt {
      grid-template: "bild frage" auto "bild name" auto "bild knoepfe" auto "bild zurueck" 1fr / var(--bild) minmax(0, 1fr);
      padding: 6px;
      gap: 4px 12px;
    }
    .runde .gewaehlt {
      --bild: min(100dvh - 150px, 40vw);
    }
    .frage {
      min-height: 2.8em;
    }
    details.name {
      font-size: 14px;
      min-height: 46px;
    }
    .name strong {
      font-size: 17px;
      margin-top: 0;
    }
    .entscheidung button {
      padding: 6px;
    }
    .beamer {
      padding: 8px;
      gap: 8px;
    }
    .beamer .gewaehlt {
      --bild: min(100dvh - 86px, 40vw);
    }
    .beamer details.name {
      font-size: 14px;
      min-height: 46px;
    }
    /* Beim Benennen zaehlt das Zeichen, der Punktestand kommt danach wieder */
    .beamer.offen > :global(.stand) {
      display: none;
    }
    /* Beim Waehlen: Blatt links, Punktestand daneben */
    .beamer:not(.offen) {
      display: grid;
      grid-template: "kopf kopf" auto "blatt stand" auto "blatt text" 1fr / minmax(0, 3fr) minmax(0, 2fr);
    }
    .beamer:not(.offen) > .zeile {
      grid-area: kopf;
    }
    .beamer:not(.offen) > :global(.stand) {
      grid-area: stand;
      grid-template-columns: minmax(0, 1fr);
    }
    .beamer > .am-zug {
      grid-area: text;
    }
    .beamer-blatt {
      --blatt-rest: 72px;
      grid-area: blatt;
    }
    .beamer-blatt :global(.legende) {
      display: none;
    }
  }
  /* Ab der ersten Runde steht das Spiel oben, alles andere darunter */
  .info.nach,
  .spalten.nach {
    order: 1;
  }
  @media (max-width: 760px) {
    header.nach {
      order: 2;
    }
    .spalten,
    .teams {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
