<script lang="ts">
  // Seite der Mitspieler: mit Namen beitreten, reihum Karten auf dem gemeinsamen Feld aufdecken.
  // Fuer das Handy gebaut.
  import { onDestroy } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { fehlerText, folgen } from "../lib/bingo";
  import { motiveNachNummer, spielerApi, teamFarbe, type Motive, type SpielerAnsicht } from "../lib/memory";
  import Aufgedeckt from "./Aufgedeckt.svelte";
  import Gefunden from "./Gefunden.svelte";
  import Rangliste from "./Rangliste.svelte";
  import Spielfeld from "./Spielfeld.svelte";

  let { token }: { token: string } = $props();

  /** Platz fuer eine Zeile Rangliste unter dem Feld. */
  const RANGLISTE_PX = 46;
  /** Handy quer: Kasten und Rangliste neben statt ueber und unter dem Feld (wie im CSS). */
  const quer = new MediaQuery("(orientation: landscape) and (max-height: 600px)");

  const TEAMS: (0 | 1)[] = [0, 1];

  // svelte-ignore state_referenced_locally
  const api = spielerApi(token);
  let ansicht = $state<SpielerAnsicht | null>(null);
  let motive = $state<Motive>({});
  /** Runde, zu der die Motive gehoeren. */
  let motiveNr: number | null = null;
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let hinweis = $state<string | null>(null);
  let name = $state("");
  let team = $state<0 | 1 | null>(null);
  let laeuft = $state(false);

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      ansicht = a;
      hinweis = null;
      if (a.runde && a.runde.nr !== motiveNr) void motiveLaden(a.runde.nr);
    },
    () => (beendet = true),
    (f) => (verbindung = f),
  );
  onDestroy(verfolgung.stopp);

  async function motiveLaden(nr: number): Promise<void> {
    motiveNr = nr;
    try {
      motive = motiveNachNummer(await api.motive());
    } catch {
      // kommt mit der naechsten Aktualisierung erneut
      motiveNr = null;
    }
  }

  async function beitreten(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (laeuft) return;
    laeuft = true;
    hinweis = null;
    try {
      await api.beitreten(name, team);
      verfolgung.neuLaden();
    } catch (err) {
      hinweis = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  async function aufdecken(karte: number): Promise<void> {
    if (laeuft) return;
    laeuft = true;
    hinweis = null;
    try {
      await api.aufdecken(karte);
    } catch (err) {
      hinweis = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  const runde = $derived(ansicht?.runde ?? null);
  const ich = $derived(ansicht?.ich ?? null);
  const ichDran = $derived(!!runde?.laeuft && !runde.wartet && ich?.partei != null && runde.am_zug === ich.partei);
  const mitTeams = $derived(ansicht?.modus === "teams");
</script>

<main class="seite">
  <header>
    <h1>Memory</h1>
    {#if ich && ansicht}
      <span class="ich">{ich.name}{#if mitTeams}&nbsp;· {ansicht.teams[ich.team].name}{/if}</span>
    {/if}
  </header>

  {#if verbindung}<div class="hinweis fehler">Verbindung unterbrochen: {verbindung}</div>{/if}

  {#if beendet}
    <section class="box">
      <h2>Spiel beendet</h2>
      <p>Die Spielleitung hat diese Spielsitzung beendet. Danke fürs Mitspielen!</p>
    </section>
  {:else if !ansicht}
    <p class="muted">Lade …</p>
  {:else if !ich}
    <form class="box" onsubmit={beitreten}>
      <h2>Mitspielen</h2>
      <p class="muted">Gib deinen Namen ein{mitTeams ? " und wähle dein Team" : ""}. Der Name gilt nur für dieses Spiel.</p>
      <input bind:value={name} maxlength="30" autocomplete="nickname" placeholder="Dein Name" aria-label="Dein Name" />
      {#if mitTeams}
        <div class="teamwahl" role="radiogroup" aria-label="Team">
          {#each TEAMS as t (t)}
            <button
              type="button"
              role="radio"
              aria-checked={team === t}
              class:gewaehlt={team === t}
              style:--farbe={teamFarbe(t)}
              onclick={() => (team = t)}
            >
              <strong>{ansicht.teams[t].name}</strong>
              <span class="muted">{ansicht.teams[t].mitglieder} dabei</span>
            </button>
          {/each}
        </div>
      {/if}
      <button class="primary gross" type="submit" disabled={laeuft || name.trim() === "" || (mitTeams && team === null)}>Beitreten</button>
      {#if hinweis}<div class="hinweis fehler">{hinweis}</div>{/if}
    </form>
  {:else if ich.status === "uebernahme"}
    <section class="box">
      <h2>Warte auf die Spielleitung</h2>
      <p>
        Den Namen „{ich.name}“ gibt es schon. Die Spielleitung muss bestätigen, dass du es bist – dann geht es auf
        diesem Gerät weiter.
      </p>
    </section>
  {:else if !runde}
    <section class="box dabei">
      <h2>Du bist dabei, {ich.name}!</h2>
      {#if mitTeams}<p>Du spielst im Team <strong>{ansicht.teams[ich.team].name}</strong>.</p>{/if}
      <p>Warte, bis die Spielleitung die Runde startet. Die Karten erscheinen dann hier.</p>
      <p class="muted">{ansicht.mitspieler} Mitspieler bisher</p>
    </section>
  {:else}
    {#if ich.partei === null}
      <div class="hinweis">Diese Runde läuft schon. Du spielst ab der nächsten mit und kannst bis dahin zuschauen.</div>
    {/if}
    <div class="spiel">
      <div class="oben">
        <Aufgedeckt {runde} {motive} ichPartei={ich.partei} />
        {#if hinweis}<div class="hinweis fehler">{hinweis}</div>{/if}
      </div>
      <Spielfeld {runde} {motive} waehlbar={ichDran && !laeuft} {aufdecken} darunter={quer.current ? 0 : RANGLISTE_PX} />
      <div class="unten">
        <Rangliste {runde} ichPartei={ich.partei} />
        <Gefunden {runde} {motive} />
        {#if !runde.laeuft}<p class="muted">Warte auf die nächste Runde.</p>{/if}
      </div>
    </div>
  {/if}
</main>

<style>
  .seite {
    max-width: 760px;
    margin: 0 auto;
    padding: max(12px, env(safe-area-inset-top)) 12px max(16px, env(safe-area-inset-bottom));
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .spiel,
  .oben,
  .unten {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  @media (orientation: landscape) and (max-height: 600px) {
    .seite {
      max-width: none;
    }
    .spiel {
      display: grid;
      grid-template: "feld oben" auto "feld unten" 1fr / minmax(0, 3fr) minmax(0, 2fr);
      --karte: clamp(60px, 11vw, 100px);
    }
    .oben {
      grid-area: oben;
    }
    .unten {
      grid-area: unten;
    }
    .spiel > :global(.rahmen) {
      grid-area: feld;
    }
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: 22px;
    color: var(--accent);
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  .ich {
    font-weight: 700;
  }
  .box {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .box p {
    margin: 0;
  }
  .dabei {
    border: 2px solid var(--ok);
  }
  .dabei h2 {
    color: var(--ok);
  }
  input {
    font-size: 17px;
    padding: 10px;
  }
  .teamwahl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .teamwahl button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 12px 8px;
    border: 2px solid var(--border);
    border-left: 8px solid var(--farbe);
    white-space: normal;
  }
  .teamwahl button strong {
    overflow-wrap: anywhere;
  }
  .teamwahl button.gewaehlt {
    border-color: var(--farbe);
    background: color-mix(in srgb, var(--farbe) 14%, var(--panel));
  }
  .gross {
    font-size: 18px;
    padding: 12px;
  }
  .hinweis {
    white-space: normal;
  }
</style>
