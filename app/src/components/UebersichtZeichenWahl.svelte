<script lang="ts">
  // Zeichenauswahl am Telefon: grosse Kacheln, mehrere Zeichen in der Reihenfolge des Antippens.
  import { RICHTUNGEN } from "../lib/uebersicht";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import {
    gruppen,
    gruppenTitel,
    LAYOUT_FILTER,
    standFilter,
    zeichenIds,
    type LayoutFilter,
    type StandFilter,
  } from "../lib/uebersichtListe";
  import LayoutMarke from "./LayoutMarke.svelte";
  import UebersichtAusblenden from "./UebersichtAusblenden.svelte";
  import UebersichtBild from "./UebersichtBild.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";
  import UebersichtVorlagen from "./UebersichtVorlagen.svelte";

  let { schliessen, projekte }: { schliessen: () => void; projekte: () => void } = $props();

  const ziel = uebersicht.ziel!;
  let stand = $state<StandFilter>("alle");
  let layout = $state<LayoutFilter>("alle");
  let suche = $state("");
  let gewaehlt = $state<string[]>([]);
  let vorlagen = $state(false);
  const liste = $derived(gruppen(stand, layout, suche, "kategorie"));

  // Ausgeblendete Zeichen lassen sich nicht einsetzen: beim Wechsel nichts ausgewaehlt lassen
  function standWaehlen(neu: StandFilter): void {
    if ((neu === "ausgeblendet") !== (stand === "ausgeblendet")) gewaehlt = [];
    stand = neu;
  }

  // Gerade ausgeblendete oder eingeblendete Zeichen aus der Auswahl nehmen
  $effect(() => {
    const da = gewaehlt.filter((id) => {
      const e = uebersicht.eintraege.get(id);
      return !!e && uebersicht.ausgeblendet(e.zeichen) === (stand === "ausgeblendet");
    });
    if (da.length < gewaehlt.length) gewaehlt = da;
  });

  function tippen(id: string): void {
    gewaehlt = gewaehlt.includes(id) ? gewaehlt.filter((x) => x !== id) : [...gewaehlt, id];
  }

  function einsetzen(): void {
    const ids = $state.snapshot(gewaehlt);
    schliessen();
    void uebersicht.einsetzen(ids, ...ziel);
  }
</script>

{#snippet kopf()}
  <div class="muted">Tippe ein Zeichen an. Mehrere kommen der Reihe nach in die nächsten freien Zellen.</div>
  <div class="reihe">
    <input type="search" placeholder="Zeichen suchen" aria-label="Zeichen suchen" bind:value={suche} />
    <button onclick={() => (vorlagen = true)}>+ Vorlagen</button>
  </div>
  <div class="segment" role="group" aria-label="Schildtyp">
    {#each LAYOUT_FILTER as x (x.id)}
      <button class:aktiv={layout === x.id} aria-pressed={layout === x.id} onclick={() => (layout = x.id)}>{x.label}</button>
    {/each}
  </div>
  <div class="segment" role="group" aria-label="Stand">
    {#each standFilter(layout) as x (x.id)}
      <button class:aktiv={stand === x.id} aria-pressed={stand === x.id} onclick={() => standWaehlen(x.id)}>{x.label} {x.anzahl}</button>
    {/each}
  </div>
  <UebersichtAusblenden bind:stand={() => stand, standWaehlen} ids={zeichenIds(liste)} auswahl={gewaehlt} />
{/snippet}

<UebersichtDialog titel="Zeichen für Spalte {ziel[1] + 1}, Zeile {ziel[0] + 1}" {schliessen} {kopf} voll>
  <div class="kacheln">
    {#each liste as g (g.projekt.id)}
      <div class="projekt" class:s1={g.projekt.config.layout === "s1"}>
        <LayoutMarke layout={g.projekt.config.layout} /> {gruppenTitel(g.projekt)}
      </div>
      {#each g.teile as t (t.kategorie)}
        {#if t.kategorie}<div class="kategorie">{t.kategorie}</div>{/if}
        {#each t.eintraege as e (e.zeichen.id)}
          {@const id = e.zeichen.id}
          {@const nr = gewaehlt.indexOf(id)}
          {@const fehlt = uebersicht.fehlt(id)}
          {@const anzahl = uebersicht.vorkommen(id).anzahl}
          <button
            class="kachel"
            class:an={nr >= 0}
            class:fehlt
            class:breit={e.projekt.config.layout === "s1"}
            aria-pressed={nr >= 0}
            onclick={() => tippen(id)}
          >
            <span class="bild">
              {#if fehlt}<b>{uebersicht.info.grafik_fehlt}</b>{:else}
                <UebersichtBild eintrag={e} darstellung={e.projekt.config.layout === "s1" ? "exportiert" : "grafik"} />
              {/if}
            </span>
            <span>{e.zeichen.name}</span>
            {#if anzahl}<small>✓ {anzahl}× platziert</small>{/if}
            {#if nr >= 0}<i>{nr + 1}</i>{/if}
          </button>
        {/each}
      {/each}
    {:else}
      <div class="leer">
        {#if uebersicht.eintraege.size === 0}
          <p>Noch keine Zeichen. Füge zuerst ein gespeichertes Projekt hinzu.</p>
          <button class="primary" onclick={projekte}>Projekt hinzufügen…</button>
        {:else}<p class="muted">Keine Zeichen in dieser Ansicht.</p>{/if}
      </div>
    {/each}
  </div>
  {#snippet knoepfe()}
    {#if gewaehlt.length > 0}
      <label class="richtung">
        <span>Danach weiter</span>
        <select bind:value={uebersicht.richtung}>
          {#each RICHTUNGEN as r (r.id)}<option value={r.id}>{r.label}</option>{/each}
        </select>
      </label>
    {/if}
    <button class="unten" onclick={schliessen}>Abbrechen</button>
    <button class="primary unten los" onclick={einsetzen} disabled={gewaehlt.length === 0 || stand === "ausgeblendet"}>
      {gewaehlt.length > 1 ? `${gewaehlt.length} Zeichen einsetzen` : "Zeichen einsetzen"}
    </button>
  {/snippet}
</UebersichtDialog>

{#if vorlagen}<UebersichtVorlagen schliessen={() => (vorlagen = false)} />{/if}

<style>
  .reihe {
    display: flex;
    gap: 8px;
  }
  .reihe input {
    flex: 1;
    min-width: 0;
    font-size: 16px;
    border: 1px solid var(--border);
    background: var(--panel);
    border-radius: var(--radius);
    padding: 5px 8px;
  }
  .reihe button,
  .segment button {
    min-height: 40px;
  }
  .segment {
    display: flex;
  }
  .segment button {
    flex: auto;
    min-width: 0;
    padding-inline: 3px;
    font-size: 13px;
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
  .kacheln {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 8px;
  }
  .projekt,
  .kategorie,
  .leer {
    grid-column: 1 / -1;
  }
  .projekt {
    padding: 8px 12px;
    margin: 0 -12px;
    font-weight: 700;
    background: var(--panel-2);
    border-block: 1px solid var(--border);
    overflow-wrap: anywhere;
  }
  .projekt.s1 {
    background: light-dark(#efe6f7, #33213f);
  }
  .kategorie {
    color: var(--muted);
    font-weight: 600;
    font-size: 13px;
  }
  .kachel {
    position: relative;
    grid-column: span 2;
    display: grid;
    gap: 4px;
    align-content: start;
    padding: 6px;
    white-space: normal;
    overflow-wrap: anywhere;
    line-height: 1.2;
    font-size: 13px;
    min-width: 0;
  }
  /* S1-Schilder sind breiter: zwei statt drei je Reihe */
  .kachel.breit {
    grid-column: span 3;
  }
  .kachel.fehlt {
    border-color: var(--danger);
  }
  .kachel.an {
    border-color: var(--accent);
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .bild {
    height: 66px;
    padding: 3px;
    background: #fff;
    border-radius: 4px;
    display: grid;
    place-items: center;
    min-width: 0;
  }
  .bild b {
    color: #b42318;
    font-size: 12px;
  }
  small {
    color: var(--ok);
    font-weight: 600;
  }
  i {
    position: absolute;
    right: 4px;
    top: 4px;
    min-width: 24px;
    height: 24px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    font: 700 14px sans-serif;
    background: var(--accent);
    color: var(--accent-text);
  }
  .richtung {
    width: 100%;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .richtung select {
    font-size: 16px;
    min-height: 40px;
  }
  .unten {
    flex: 1;
    min-height: 46px;
  }
  .los {
    flex: 2;
  }
</style>
