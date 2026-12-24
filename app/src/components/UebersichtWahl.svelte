<script lang="ts">
  // Uebersicht waehlen: letzte fortsetzen, neu beginnen oder eine gespeicherte oeffnen. Web-App: Liste
  // vom Server, dazu Hochladen. PC-App: Datei waehlen.
  import { api, fehlerText, istWeb } from "../lib/api";
  import { jsonDateiOeffnen, UEBERSICHT_FILTER } from "../lib/plattform";
  import type { UebersichtEintrag } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { uebersichtAusDatei } from "../lib/uebersicht";
  import UebersichtDialog from "./UebersichtDialog.svelte";

  let { start = false, fertig, schliessen }: {
    /** Einstieg von der Startseite: bietet auch Fortsetzen und Neu an. */
    start?: boolean;
    /** Die gewaehlte Uebersicht ist geladen. */
    fertig: () => void;
    schliessen: () => void;
  } = $props();

  const datum = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });

  let liste = $state.raw<UebersichtEintrag[] | null>(null);
  let suche = $state("");
  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);

  const sichtbar = $derived.by(() => {
    const s = suche.trim().toLowerCase();
    return (liste ?? []).filter((e) => [e.name, ...e.ueberschriften].some((t) => t.toLowerCase().includes(s)));
  });
  const anzahlKoffer = (n: number): string => `${n} Koffer`;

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
  if (istWeb) void sicher(async () => void (liste = await api.uebersichtenListe()));

  const neu = () =>
    sicher(async () => {
      if (!(await uebersicht.darfErsetzen("Neue Übersicht"))) return;
      uebersicht.neu();
      fertig();
    });

  async function uebernehmen(daten: unknown, name: string, serverStand = 0): Promise<void> {
    if (!(await uebersicht.darfErsetzen("Übersicht öffnen"))) return;
    uebersicht.laden(daten, name, serverStand);
    fertig();
    uebersicht.melden(`Übersicht geöffnet: ${name}`);
  }

  const vomServer = (e: UebersichtEintrag) =>
    sicher(async () => uebernehmen(await api.uebersichtLaden(e.datei), e.name, e.geaendert));

  const ausDatei = () =>
    sicher(async () => {
      const d = await jsonDateiOeffnen(UEBERSICHT_FILTER);
      if (!d) return;
      let name = uebersicht.nameAusDatei(d.name);
      if (istWeb) {
        // Erst pruefen: Auch eine Datei aus einer neueren Version darf nicht in die Liste
        uebersichtAusDatei(d.daten, uebersicht.info, uebersicht.werk);
        name = (await api.uebersichtSpeichern(name, d.daten as ReturnType<typeof uebersicht.session>, false)).name;
        liste = await api.uebersichtenListe();
      }
      await uebernehmen(d.daten, name);
    });
</script>

{#snippet kopf()}
  <div class="reihe">
    <input type="search" placeholder="Übersicht suchen" aria-label="Übersicht suchen" bind:value={suche} />
    <button onclick={ausDatei} disabled={arbeitet}>Datei hochladen…</button>
  </div>
{/snippet}

<UebersichtDialog
  titel={start ? "Sortierkoffer beschriften" : "Übersicht öffnen"}
  {schliessen}
  voll={istWeb}
  breite={620}
  kopf={istWeb ? kopf : undefined}
>
  {#if start && !uebersicht.leer}
    <button class="eintrag weiter" onclick={fertig} disabled={arbeitet}>
      <b>Weiterarbeiten: {uebersicht.name || "Übersicht ohne Namen"}</b>
      <small>
        {anzahlKoffer(uebersicht.stand.koffer.length)}, zuletzt auf diesem Gerät bearbeitet{uebersicht.geaendert
          ? ", noch nicht gespeichert"
          : ""}
      </small>
    </button>
  {/if}
  {#if istWeb}
    {#if start}<h4>Auf dem Server gespeichert</h4>{/if}
    {#each sichtbar as e (e.datei)}
      <button class="eintrag" onclick={() => vomServer(e)} disabled={arbeitet}>
        <b>{e.name}</b>
        {#if e.ueberschriften.length > 0}<span class="ueberschriften">{e.ueberschriften.join(", ")}</span>{/if}
        <small>{anzahlKoffer(e.koffer)}, {e.zeichen} Zeichen, gespeichert am {datum.format(e.geaendert)}</small>
      </button>
    {:else}
      {#if liste?.length === 0}
        <p class="muted">
          Noch keine Übersicht gespeichert. Mit „Übersicht speichern…“ legst du sie hier ab. Eine Übersichtsdatei von
          deinem Gerät fügst du mit „Datei hochladen…“ hinzu.
        </p>
      {:else if liste}
        <p class="muted">Keine Übersicht gefunden.</p>
      {:else if !fehler}
        <p class="muted">Lade …</p>
      {/if}
    {/each}
  {:else}
    <button class="eintrag" onclick={ausDatei} disabled={arbeitet}>
      <b>Übersicht öffnen…</b>
      <small>Übersichtsdateien (*.tzdg-uebersicht.json) liegen auch in den Ordnern deiner Exporte.</small>
    </button>
  {/if}
  {#if fehler}<div class="hinweis fehler" role="alert">{fehler}</div>{/if}
  {#snippet knoepfe()}
    <button onclick={schliessen}>Abbrechen</button>
    {#if start}<button class="primary" onclick={neu} disabled={arbeitet}>Neue Übersicht</button>{/if}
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
  .eintrag {
    display: grid;
    gap: 2px;
    text-align: left;
    padding: 10px 12px;
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .weiter {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  small {
    font-size: 13px;
    color: var(--muted);
  }
  .ueberschriften {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }
  h4 {
    margin: 6px 0 0;
    font-size: 14px;
  }
  p {
    margin: 0;
  }
  @media (max-width: 760px) {
    .reihe input {
      font-size: 16px;
    }
    .reihe button {
      min-height: 40px;
    }
  }
</style>
