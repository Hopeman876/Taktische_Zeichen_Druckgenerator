<script lang="ts">
  // Team-Seite: mit Namen einem Team beitreten, Feld waehlen, gewaehlte Zeichen des anderen Teams
  // als Fenster sehen (ohne Namen), Historie. Fuer das Handy gebaut.
  import { onDestroy } from "svelte";
  import { fehlerText, folgen } from "../lib/bingo";
  import { anderes, endeText, gewaehltVon, lage, TEAM_FARBEN, TEAMS, teamApi, type Team, type TeamAnsicht } from "../lib/schiffe";
  import Historie from "./Historie.svelte";
  import Punktestand from "./Punktestand.svelte";
  import Spielblatt from "./Spielblatt.svelte";

  let { token }: { token: string } = $props();

  const api = teamApi(token);
  let ansicht = $state<TeamAnsicht | null>(null);
  let bilder = $state<Record<number, string>>({});
  let beendet = $state(false);
  let verbindung = $state<string | null>(null);
  let hinweis = $state<string | null>(null);
  let name = $state("");
  let team = $state<Team | null>(null);
  let laeuft = $state(false);
  /** Fenster mit dem Zeichen ausgeblendet (je gewaehltem Feld). */
  let ausgeblendet = $state<number | null>(null);

  const verfolgung = folgen(
    api.lesen,
    (a) => {
      ansicht = a;
      if (a.ich?.status === "aktiv" && Object.keys(bilder).length === 0) void bilderLaden();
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

  async function beitreten(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (laeuft || team === null) return;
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

  async function waehlen(feld: number): Promise<void> {
    const r = ansicht?.runde;
    if (!r || laeuft || !confirm(`Feld ${lage(feld, r.spalten)} wählen?`)) return;
    laeuft = true;
    hinweis = null;
    try {
      await api.schiessen(feld);
      verfolgung.neuLaden();
    } catch (err) {
      hinweis = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  const runde = $derived(ansicht?.runde ?? null);
  const meinTeam = $derived(ansicht?.ich?.team ?? null);
  const offen = $derived(runde?.laeuft ? runde.offen : null);
  const wirDran = $derived(!!runde?.laeuft && !offen && runde.am_zug === meinTeam);
  /** Das andere Team hat gewaehlt: wir muessen das Zeichen benennen. */
  const gefragt = $derived(offen !== null && offen.team !== meinTeam);
  const teams = $derived(ansicht?.teams ?? []);
</script>

<main class="seite" class:spielt={!!runde && ansicht?.ich?.status === "aktiv"}>
  <header>
    <h1>Schiffe versenken</h1>
    {#if ansicht?.ich}
      <span class="ich" style:color={TEAM_FARBEN[ansicht.ich.team]}>{ansicht.ich.name} · {teams[ansicht.ich.team]?.name}</span>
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
  {:else if !ansicht.ich}
    <form class="box" onsubmit={beitreten}>
      <h2>Mitspielen</h2>
      <p class="muted">Gib deinen Namen ein und wähle dein Team. Der Name gilt nur für dieses Spiel.</p>
      <input bind:value={name} maxlength="30" autocomplete="nickname" placeholder="Dein Name" aria-label="Dein Name" />
      <div class="teamwahl" role="radiogroup" aria-label="Team">
        {#each TEAMS as t (t)}
          <button
            type="button"
            role="radio"
            aria-checked={team === t}
            class:gewaehlt={team === t}
            style:--farbe={TEAM_FARBEN[t]}
            onclick={() => (team = t)}
          >
            <strong>{ansicht.teams[t].name}</strong>
            <span class="muted">{ansicht.teams[t].mitglieder} dabei</span>
          </button>
        {/each}
      </div>
      <button class="primary gross" type="submit" disabled={laeuft || name.trim() === "" || team === null}>Beitreten</button>
    </form>
  {:else if ansicht.ich.status === "uebernahme"}
    <section class="box">
      <h2>Warte auf die Spielleitung</h2>
      <p>
        Den Namen „{ansicht.ich.name}“ gibt es schon. Die Spielleitung muss bestätigen, dass du es bist – dann
        geht es auf diesem Gerät weiter.
      </p>
    </section>
  {:else if !runde}
    <section class="box dabei">
      <h2>Du bist dabei, {ansicht.ich.name}!</h2>
      <p>Du spielst im Team <strong style:color={TEAM_FARBEN[ansicht.ich.team]}>{teams[ansicht.ich.team]?.name}</strong>.</p>
      <p>Warte, bis die Spielleitung die Runde startet. Das Blatt erscheint dann hier.</p>
    </section>
  {:else}
    <Punktestand {runde} {teams} {meinTeam} />
    <div class="status" aria-live="polite">
      <span>
        {#if !runde.laeuft}
          <strong>Runde {runde.nr} ist vorbei: {endeText(runde.ende, teams)}</strong>
        {:else if offen && !gefragt}
          Ihr habt <strong>{offen.lage}</strong> gewählt (von {gewaehltVon(offen)}) – {teams[anderes(offen.team)]?.name} benennt das Zeichen.
        {:else if offen}
          {teams[offen.team]?.name} hat <strong>{offen.lage}</strong> gewählt (von {gewaehltVon(offen)}) – benennt das Zeichen!
        {:else if wirDran}
          <strong>Ihr seid dran:</strong> Wählt ein Feld.
        {:else}
          {teams[runde.am_zug]?.name} wählt ein Feld …
        {/if}
      </span>
    </div>
    <div class="blatt-platz"><Spielblatt {runde} {bilder} {teams} waehlbar={wirDran && !laeuft} {waehlen} /></div>
    {#if hinweis}<div class="hinweis fehler">{hinweis}</div>{/if}
    <Historie schuesse={runde.schuesse} {teams} {bilder} />
    {#if !runde.laeuft}<p class="muted">Die Namen stehen jetzt in der Historie. Warte auf die nächste Runde.</p>{/if}
  {/if}
  {#if hinweis && !runde}<div class="hinweis fehler">{hinweis}</div>{/if}
</main>

{#if gefragt && offen && ausgeblendet !== offen.id}
  <div class="overlay" role="alertdialog" aria-modal="true" aria-labelledby="frage-titel">
    <div class="fenster" style:--farbe={TEAM_FARBEN[offen.team]}>
      <h2 id="frage-titel">Wie heißt dieses Zeichen?</h2>
      <p class="muted">{teams[offen.team]?.name} hat <strong>{offen.lage}</strong> gewählt (von {gewaehltVon(offen)}).</p>
      {#if bilder[offen.zeichen]}<img src={bilder[offen.zeichen]} alt="Gewähltes Zeichen" />{/if}
      <p>Nennt den Namen der Spielleitung.</p>
      <button onclick={() => (ausgeblendet = offen?.id ?? null)}>Ausblenden</button>
    </div>
  </div>
{/if}

<style>
  .seite {
    max-width: 640px;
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
    flex-wrap: wrap;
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
    border-color: var(--ok);
    border-width: 2px;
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
    color: var(--farbe);
    overflow-wrap: anywhere;
  }
  .teamwahl button.gewaehlt {
    border-color: var(--farbe);
    background: color-mix(in srgb, var(--farbe) 12%, var(--panel));
  }
  .gross {
    font-size: 18px;
    padding: 12px;
  }
  .status {
    background: var(--accent-soft);
    border-radius: var(--radius);
    padding: 8px 12px;
    font-size: 16px;
    line-height: 1.35;
    /* Platz fuer zwei Zeilen, damit das Blatt beim Zugwechsel nicht springt */
    min-height: calc(2.7em + 16px);
    display: grid;
    align-content: center;
  }
  .status > span {
    display: block;
  }
  .blatt-platz {
    --blatt-rest: 340px;
    min-width: 0;
  }
  .hinweis {
    white-space: normal;
  }
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(10, 16, 24, 0.6);
    display: grid;
    place-items: center;
    padding: 12px;
  }
  .fenster {
    --bild: min(420px, 75vw, 100dvh - 250px);
    background: var(--panel);
    border: 4px solid var(--farbe);
    border-radius: 12px;
    padding: 18px;
    width: min(480px, 100%);
    max-height: calc(100dvh - 24px);
    overflow: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    text-align: center;
  }
  .fenster p {
    margin: 0;
  }
  .fenster img {
    width: var(--bild);
    height: var(--bild);
    object-fit: contain;
    background: #fff;
    border-radius: 8px;
  }
  /* Handy quer: Blatt links, alles andere daneben */
  @media (orientation: landscape) and (max-height: 500px) {
    .seite.spielt {
      max-width: none;
      display: grid;
      grid-template: repeat(9, auto) 1fr / minmax(0, 3fr) minmax(0, 2fr);
      gap: 0 12px;
    }
    .seite.spielt > :global(*) {
      grid-column: 2;
      margin-bottom: 8px;
    }
    .seite.spielt > .blatt-platz {
      --blatt-rest: 30px;
      grid-column: 1;
      grid-row: 1 / -1;
    }
    .fenster {
      --bild: min(100dvh - 60px, 45vw);
      width: min(760px, 100%);
      padding: 10px;
      display: grid;
      grid-template: "bild titel" auto "bild wer" auto "bild bitte" auto "bild knopf" 1fr / auto minmax(0, 1fr);
      justify-items: center;
      align-items: start;
    }
    .fenster img {
      grid-row: 1 / -1;
      grid-column: 1;
    }
  }
</style>
