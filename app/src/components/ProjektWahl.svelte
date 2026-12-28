<script lang="ts">
  // Projekte waehlen. Web-App: Liste der auf dem Server gespeicherten Projekte, dazu Hochladen.
  // PC-App: Dateien waehlen oder ins Fenster ziehen, mit Vorschau vor dem Hinzufuegen.
  import { api, fehlerText, istWeb } from "../lib/api";
  import {
    aufDateiDrop,
    browserDateienLesen,
    jsonDateienOeffnen,
    pfadeLesen,
    PROJEKT_FILTER,
    PROJEKT_ODER_SET_FILTER,
    type JsonDatei,
  } from "../lib/plattform";
  import { istSetDatei, zeichenAusDatei, type GeleseneDatei } from "../lib/setdatei";
  import { store } from "../lib/store.svelte";
  import type { DruckConfig, Layout, ProjektEintrag, Session, UebersichtProjekt } from "../lib/types";
  import { projektAusDatei } from "../lib/uebersicht";
  import LayoutMarke from "./LayoutMarke.svelte";
  import Miniatur from "./Miniatur.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  /** Gewaehltes Projekt: Rohdaten der Datei und die gelesene Fassung. */
  interface Gewaehlt {
    projekt: UebersichtProjekt;
    session: Session;
  }

  let {
    titel,
    mehrere = false,
    vorhanden = [],
    uebernehmen,
    setOeffnen,
    schliessen,
  }: {
    titel: string;
    mehrere?: boolean;
    /** Namen, die schon enthalten sind (ausgegraut). */
    vorhanden?: string[];
    uebernehmen: (liste: Gewaehlt[]) => void;
    /** Zeichen-Set statt Projekt gewaehlt; ohne diese Angabe werden Sets mit einem Hinweis abgelehnt. */
    setOeffnen?: (set: GeleseneDatei) => void;
    schliessen: () => void;
  } = $props();

  const KEINE_PROJEKTDATEI = "Das ist keine Projektdatei des Druckgenerators (*.tzdg.json).";
  const SET_ABGELEHNT =
    "Das ist ein Zeichen-Set ohne Layout und Texte. Öffne es zuerst mit „Projekt öffnen…“ und speichere es als Projekt.";
  const grund = (d: JsonDatei): string => (istSetDatei(d.daten) ? SET_ABGELEHNT : KEINE_PROJEKTDATEI);
  const VORSCHAU_NAMEN = 4;
  const datum = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const werk = $state.snapshot(store.info!.werkseinstellungen) as DruckConfig;

  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);

  function lies(d: JsonDatei): Gewaehlt | null {
    const projekt = projektAusDatei(d.name, d.daten, werk);
    return projekt && { projekt, session: d.daten as Session };
  }

  // Web-App: Liste vom Server -----------------------------------------------------------------
  let liste = $state.raw<ProjektEintrag[] | null>(null);
  let suche = $state("");
  let layout = $state<"alle" | Layout>("alle");
  let auswahl = $state<string[]>([]);
  const sichtbar = $derived(
    (liste ?? []).filter(
      (p) => (layout === "alle" || p.layout === layout) && p.name.toLowerCase().includes(suche.trim().toLowerCase()),
    ),
  );

  async function listeLaden(): Promise<void> {
    try {
      liste = await api.projekteListe();
    } catch (e) {
      fehler = fehlerText(e);
    }
  }
  if (istWeb) void listeLaden();

  function umschalten(p: ProjektEintrag): void {
    if (auswahl.includes(p.datei)) auswahl = auswahl.filter((d) => d !== p.datei);
    else auswahl = mehrere ? [...auswahl, p.datei] : [p.datei];
  }

  /** Legt hochgeladene Dateien in der Liste ab und waehlt sie gleich aus. */
  async function hochladen(dateien: JsonDatei[]): Promise<void> {
    const set = setOeffnen && dateien.find((d) => istSetDatei(d.daten));
    if (setOeffnen && set) return setOeffnen(zeichenAusDatei(set));
    const abgelehnt: string[] = [];
    for (const d of dateien) {
      const g = lies(d);
      if (!g) {
        abgelehnt.push(`${d.name}: ${grund(d)}`);
        continue;
      }
      try {
        const { datei } = await api.projektSpeichern(g.projekt.name, g.session, false);
        if (!auswahl.includes(datei)) auswahl = mehrere ? [...auswahl, datei] : [datei];
      } catch (e) {
        abgelehnt.push(`${d.name}: ${fehlerText(e)}`);
      }
    }
    await listeLaden();
    auswahl = auswahl.filter((d) => liste?.some((p) => p.datei === d && !vorhanden.includes(p.name)));
    if (abgelehnt.length > 0) fehler = abgelehnt.join("\n");
  }

  async function vomServer(): Promise<void> {
    const fertig: Gewaehlt[] = [];
    for (const datei of auswahl) {
      const g = lies({ name: datei, daten: await api.projektLaden(datei) });
      if (!g) throw new Error(`${datei}: ${KEINE_PROJEKTDATEI}`);
      fertig.push(g);
    }
    uebernehmen(fertig);
  }

  // PC-App: gewaehlte Dateien mit Vorschau ------------------------------------------------------
  interface Gelesen {
    name: string;
    gewaehlt: Gewaehlt | null;
    /** Warum die Datei nicht geht. */
    grund: string;
    schonDrin: boolean;
  }
  let gelesen = $state.raw<Gelesen[]>([]);
  const brauchbar = $derived(gelesen.flatMap((g) => (g.gewaehlt && !g.schonDrin ? [g.gewaehlt] : [])));

  function ergaenzen(dateien: JsonDatei[]): void {
    const neu = dateien
      .filter((d) => !gelesen.some((g) => g.name === d.name))
      .map((d): Gelesen => {
        const gewaehlt = lies(d);
        return { name: d.name, gewaehlt, grund: grund(d), schonDrin: !!gewaehlt && vorhanden.includes(gewaehlt.projekt.name) };
      });
    gelesen = mehrere ? [...gelesen, ...neu] : neu.slice(0, 1);
  }

  $effect(() => aufDateiDrop((pfade) => void sicher(async () => ergaenzen(await pfadeLesen(pfade)))));

  // Gemeinsam ---------------------------------------------------------------------------------
  async function sicher(fn: () => Promise<void>): Promise<void> {
    if (arbeitet) return;
    arbeitet = true;
    fehler = null;
    try {
      await fn();
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      arbeitet = false;
    }
  }

  const annehmen = (d: JsonDatei[]): Promise<void> => (istWeb ? hochladen(d) : Promise.resolve(ergaenzen(d)));
  const dateiWaehlen = () => sicher(async () => annehmen(await jsonDateienOeffnen(setOeffnen ? PROJEKT_ODER_SET_FILTER : PROJEKT_FILTER)));

  let zieht = $state(false);
  function fallenlassen(e: DragEvent): void {
    e.preventDefault();
    zieht = false;
    const dateien = [...(e.dataTransfer?.files ?? [])];
    if (dateien.length > 0) void sicher(async () => annehmen(await browserDateienLesen(dateien)));
  }

  const anzahl = $derived(istWeb ? auswahl.length : brauchbar.length);
  const bestaetigen = () =>
    sicher(async () => {
      if (istWeb) await vomServer();
      else uebernehmen(brauchbar);
    });
</script>

{#snippet kopf()}
  <div class="reihe">
    <input type="search" placeholder="Projekt suchen" aria-label="Projekt suchen" bind:value={suche} />
    <button onclick={dateiWaehlen} disabled={arbeitet}>Datei hochladen…</button>
  </div>
  <div class="segment" role="group" aria-label="Schildtyp">
    {#each [["alle", "Alle"], ["s2", "S2 einfach"], ["s1", "S1 doppelt"]] as const as [id, label] (id)}
      <button class:aktiv={layout === id} aria-pressed={layout === id} onclick={() => (layout = id)}>{label}</button>
    {/each}
  </div>
{/snippet}

<UebersichtDialog {titel} {schliessen} voll={istWeb} breite={620} kopf={istWeb ? kopf : undefined}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="ablage"
    class:zieht
    ondragover={(e) => {
      e.preventDefault();
      zieht = true;
    }}
    ondragleave={() => (zieht = false)}
    ondrop={fallenlassen}
  >
    {#if istWeb}
      {#each sichtbar as p (p.datei)}
        {@const drin = vorhanden.includes(p.name)}
        {@const an = auswahl.includes(p.datei)}
        <button class="projekt" class:an disabled={drin || arbeitet} aria-pressed={an} onclick={() => umschalten(p)}>
          <span class="haken">{an || drin ? "✓" : ""}</span>
          <span class="name">
            <LayoutMarke layout={p.layout} /> <b>{p.name}</b>
            <small>
              {#if drin}Schon in dieser Übersicht{:else}{p.anzahl} Zeichen, gespeichert am {datum.format(p.geaendert)}{/if}
            </small>
          </span>
          <span class="bilder">
            {#each new Set(p.bilder) as pfad (pfad)}
              <span><Miniatur vorlage={{ name: "", format: "svg", vorlage: { art: "datei", pfad } }} px={48} /></span>
            {/each}
          </span>
        </button>
      {:else}
        {#if liste?.length === 0}
          <p class="muted">
            Noch kein Projekt gespeichert. Jedes exportierte und jedes mit „Projekt speichern…“ gesicherte Projekt
            erscheint hier. Eine Projektdatei{setOeffnen ? " oder ein Zeichen-Set" : ""} von deinem Gerät fügst du mit
            „Datei hochladen…“ hinzu.
          </p>
        {:else if liste}
          <p class="muted">Kein Projekt gefunden.</p>
        {:else if !fehler}
          <p class="muted">Lade …</p>
        {/if}
      {/each}
    {:else}
      <div class="feld-ablage">
        <button class="primary" onclick={dateiWaehlen} disabled={arbeitet}>Projektdateien auswählen…</button>
        <span class="muted">
          Projektdateien (*.tzdg.json) liegen in den Ordnern deiner Exporte. Du kannst sie auch hierher ziehen.
        </span>
      </div>
      {#each gelesen as g (g.name)}
        {#if !g.gewaehlt}
          <div class="hinweis fehler"><b>{g.name}</b>{"\n"}{g.grund}</div>
        {:else}
          {@const p = g.gewaehlt.projekt}
          <div class="datei" class:drin={g.schonDrin}>
            <div><LayoutMarke layout={p.config.layout} /> <b>{p.name}</b></div>
            <small>
              {#if g.schonDrin}Schon in dieser Übersicht{:else}
                {p.zeichen.length} Zeichen: {p.zeichen.slice(0, VORSCHAU_NAMEN).map((z) => z.name).join(", ")}{p.zeichen
                  .length > VORSCHAU_NAMEN
                  ? " …"
                  : ""}
              {/if}
            </small>
          </div>
        {/if}
      {/each}
    {/if}
    {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
  </div>
  {#snippet knoepfe()}
    <button onclick={schliessen}>Abbrechen</button>
    <button class="primary" onclick={bestaetigen} disabled={anzahl === 0 || arbeitet}>
      {mehrere ? (anzahl > 1 ? `${anzahl} Projekte hinzufügen` : "Hinzufügen") : "Öffnen"}
    </button>
  {/snippet}
</UebersichtDialog>

<style>
  .reihe {
    display: flex;
    gap: 8px;
  }
  .reihe input {
    flex: 1;
    min-width: 0;
    border: 1px solid var(--border);
    background: var(--panel);
    border-radius: var(--radius);
    padding: 5px 8px;
  }
  .segment {
    display: flex;
  }
  .segment button {
    flex: 1;
    border-radius: 0;
    margin-left: -1px;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
    margin: 0;
  }
  .segment button:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment .aktiv {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .ablage {
    display: grid;
    gap: 8px;
    align-content: start;
    min-height: 160px;
  }
  .zieht {
    outline: 3px dashed var(--accent);
    outline-offset: 4px;
  }
  .projekt {
    display: flex;
    gap: 10px;
    align-items: center;
    text-align: left;
    padding: 8px 10px;
    white-space: normal;
  }
  .projekt.an {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .haken {
    width: 20px;
    height: 20px;
    border: 1px solid var(--muted);
    border-radius: 4px;
    display: grid;
    place-items: center;
    flex: none;
    font-weight: 700;
    line-height: 1;
  }
  .an .haken {
    background: var(--accent);
    color: var(--accent-text);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    font-size: 13px;
    color: var(--muted);
  }
  .bilder {
    display: flex;
    gap: 4px;
    flex: none;
  }
  .bilder span {
    width: 38px;
  }
  .feld-ablage {
    display: grid;
    gap: 8px;
    justify-items: center;
    text-align: center;
    border: 2px dashed var(--accent);
    border-radius: 8px;
    padding: 20px 14px;
    background: var(--accent-soft);
  }
  .datei {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 8px 10px;
    overflow-wrap: anywhere;
  }
  .drin {
    opacity: 0.6;
  }
  p {
    margin: 0;
  }
  @media (max-width: 760px) {
    .bilder span:nth-child(n + 2) {
      display: none;
    }
    .reihe input {
      font-size: 16px;
    }
    .reihe button,
    .segment button {
      min-height: 40px;
    }
  }
</style>
