<script lang="ts">
  // Zeichenliste links neben dem Blatt: filtern, suchen, auf das Blatt ziehen oder einsetzen.
  import { uebersicht } from "../lib/uebersicht.svelte";
  import {
    gruppen,
    gruppenTitel,
    LAYOUT_FILTER,
    SORTIERUNGEN,
    standFilter,
    type LayoutFilter,
    type Sortierung,
    type StandFilter,
  } from "../lib/uebersichtListe";
  import { ziehen } from "../lib/uebersichtZiehen.svelte";
  import LayoutMarke from "./LayoutMarke.svelte";
  import UebersichtBild from "./UebersichtBild.svelte";

  let { projekte, vorlagen }: { projekte: () => void; vorlagen: () => void } = $props();

  let stand = $state<StandFilter>("alle");
  let layout = $state<LayoutFilter>("alle");
  let sortierung = $state<Sortierung>("kategorie");
  let suche = $state("");

  let wurzel: HTMLElement | undefined = $state();
  $effect(() => {
    ziehen.liste = wurzel ?? null;
  });

  const liste = $derived(gruppen(stand, layout, suche, sortierung));
  const anzahlProjekte = $derived(uebersicht.stand.projekte.filter((p) => p.herkunft === "projekt").length);

  function einsetzen(id: string): void {
    const ziel = uebersicht.ziel;
    if (ziel) void uebersicht.einsetzen([id], ...ziel);
  }
</script>

<section class="liste" class:ueber={ziehen.ueberListe} bind:this={wurzel} aria-label="Zeichen">
  <div class="kopf">
    <div class="reihe" data-tour="uebersicht-projekte">
      <strong class="breit">{anzahlProjekte === 1 ? "1 Projekt" : `${anzahlProjekte} Projekte`}</strong>
      <button onclick={projekte}>Projekte…</button>
    </div>
    <div class="reihe">
      <input type="search" class="breit" placeholder="Zeichen suchen" aria-label="Zeichen suchen" bind:value={suche} />
      <button onclick={vorlagen} title="Zeichen aus dem Vorlagenordner ergänzen">+ Vorlagen</button>
    </div>
    <div class="segment" role="group" aria-label="Schildtyp">
      {#each LAYOUT_FILTER as x (x.id)}
        <button class:aktiv={layout === x.id} aria-pressed={layout === x.id} onclick={() => (layout = x.id)}>{x.label}</button>
      {/each}
    </div>
    <div class="segment" role="group" aria-label="Stand">
      {#each standFilter(layout) as x (x.id)}
        <button
          class:aktiv={stand === x.id}
          class:warnung={x.id === "fehlt" && x.anzahl > 0 && stand !== x.id}
          aria-pressed={stand === x.id}
          onclick={() => (stand = x.id)}>{x.label} {x.anzahl}</button
        >
      {/each}
    </div>
    <select bind:value={sortierung} aria-label="Sortierung">
      {#each SORTIERUNGEN as x (x.id)}<option value={x.id}>{x.label}</option>{/each}
    </select>
  </div>
  <div class="eintraege" data-tour="uebersicht-liste">
    {#each liste as g (g.projekt.id)}
      <div class="projekt" class:s1={g.projekt.config.layout === "s1"}>
        <LayoutMarke layout={g.projekt.config.layout} /><span>{gruppenTitel(g.projekt)}</span>
      </div>
      {#each g.teile as t (t.kategorie)}
        {#if t.kategorie}<div class="kategorie">{t.kategorie}</div>{/if}
        {#each t.eintraege as e (e.zeichen.id)}
          {@const id = e.zeichen.id}
          {@const v = uebersicht.vorkommen(id)}
          {@const fehlt = uebersicht.fehlt(id)}
          <!-- Tastatur und Vorleseprogramme nutzen „Einsetzen“, Ziehen ist eine Abkuerzung -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="eintrag"
            class:fehlt
            class:s1={e.projekt.config.layout === "s1"}
            onpointerdown={(ev) => !(ev.target as HTMLElement).closest("button") && ziehen.vonListe(ev, id)}
          >
            <span class="mini">
              <UebersichtBild eintrag={e} darstellung={e.projekt.config.layout === "s1" ? "exportiert" : "grafik"} />
            </span>
            <span class="name">
              {e.zeichen.name}
              {#if e.zeichen.text}<small>{e.zeichen.text}</small>{/if}
              {#if fehlt}<small class="rot">{uebersicht.info.grafik_fehlt}</small>{/if}
              {#if v.anzahl > 0}
                <small class="ok">✓ {v.anzahl}× in {uebersicht.stand.bezeichnung} {v.koffer.join(", ")}</small>
              {:else if !fehlt}
                <small>nicht platziert</small>
              {/if}
            </span>
            <button
              onclick={() => einsetzen(id)}
              disabled={!uebersicht.ziel}
              title={uebersicht.ziel ? "In die ausgewählte Zelle einsetzen" : "Wähle zuerst eine Zelle auf dem Blatt"}
              aria-label="{e.zeichen.name} einsetzen">Einsetzen</button
            >
          </div>
        {/each}
      {/each}
    {:else}
      <div class="leer">
        {#if uebersicht.eintraege.size === 0}
          <p>Noch keine Zeichen. Füge ein gespeichertes Projekt hinzu.</p>
          <button class="primary" onclick={projekte}>Projekt hinzufügen…</button>
        {:else}
          <p class="muted">Keine Zeichen in dieser Ansicht.</p>
        {/if}
      </div>
    {/each}
  </div>
</section>

<style>
  .liste {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    background: var(--panel);
  }
  .ueber {
    outline: 3px dashed var(--danger);
    outline-offset: -4px;
  }
  .kopf {
    padding: 10px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 7px;
    border-bottom: 1px solid var(--border);
  }
  .reihe {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .breit {
    flex: 1;
    min-width: 0;
  }
  input[type="search"] {
    border: 1px solid var(--border);
    background: var(--panel);
    border-radius: var(--radius);
    padding: 4px 7px;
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
  .segment .warnung {
    color: var(--danger);
  }
  .eintraege {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 0 6px 6px;
  }
  .projekt {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 9px 8px;
    margin: 0 -6px 2px;
    font-weight: 700;
    background: var(--panel-2);
    border-bottom: 1px solid var(--border);
    overflow-wrap: anywhere;
    position: sticky;
    top: 0;
    z-index: 1;
  }
  .projekt.s1 {
    background: light-dark(#efe6f7, #33213f);
  }
  .kategorie {
    font-weight: 600;
    font-size: 13px;
    padding: 8px 6px 3px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .eintrag {
    display: flex;
    align-items: center;
    gap: 8px;
    border: 1px solid transparent;
    border-radius: var(--radius);
    padding: 4px 6px;
    cursor: grab;
    user-select: none;
    -webkit-user-select: none;
    /* Finger: senkrecht scrollt die Liste, zur Seite zieht das Zeichen */
    touch-action: pan-y;
  }
  .eintrag:hover {
    background: var(--accent-soft);
  }
  .eintrag.fehlt {
    border-color: var(--danger);
  }
  .mini {
    width: 52px;
    height: 40px;
    flex: none;
    padding: 2px;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: 4px;
  }
  .s1 .mini {
    width: 76px;
  }
  .name {
    flex: 1;
    min-width: 0;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    font-size: 12.5px;
    color: var(--muted);
  }
  small.ok {
    color: var(--ok);
    font-weight: 600;
  }
  small.rot {
    color: var(--danger);
  }
  .eintrag button {
    flex: none;
    padding: 4px 8px;
    font-size: 13px;
  }
  .leer {
    padding: 14px 8px;
  }
  .leer p {
    margin: 0 0 10px;
  }
</style>
