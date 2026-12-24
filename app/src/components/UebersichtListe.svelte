<script lang="ts">
  // Zeichenliste links neben dem Blatt: filtern, suchen, auf das Blatt ziehen oder einsetzen.
  import { uebersicht } from "../lib/uebersicht.svelte";
  import {
    gruppen,
    gruppenTitel,
    LAYOUT_FILTER,
    SORTIERUNGEN,
    standFilter,
    zeichenIds,
    type LayoutFilter,
    type Sortierung,
    type StandFilter,
  } from "../lib/uebersichtListe";
  import { RICHTUNGEN } from "../lib/uebersicht";
  import { ziehen } from "../lib/uebersichtZiehen.svelte";
  import LayoutMarke from "./LayoutMarke.svelte";
  import UebersichtAusblenden from "./UebersichtAusblenden.svelte";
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

  const ids = $derived(zeichenIds(liste));
  /** Angeklickte Zeichen in dieser Reihenfolge; nur was die Liste gerade zeigt, zaehlt. */
  let angeklickt = $state.raw<string[]>([]);
  const markiert = $derived(angeklickt.filter((id) => ids.includes(id)));
  /** Zuletzt angeklicktes Zeichen fuer „Umschalt + Klick“. */
  let anker: string | null = null;

  /** Enter im Suchfeld setzt diesen Treffer ein: der erste noch nicht platzierte, sonst der erste. */
  const treffer = $derived(
    suche.trim() && stand !== "ausgeblendet" ? (ids.find((id) => !uebersicht.platziert(id)) ?? ids[0]) : undefined,
  );

  function klick(id: string, e: PointerEvent): void {
    const [von, bis] = [anker ? ids.indexOf(anker) : -1, ids.indexOf(id)];
    if (e.shiftKey && von >= 0) {
      const bereich = ids.slice(Math.min(von, bis), Math.max(von, bis) + 1);
      angeklickt = [...markiert, ...bereich.filter((x) => !markiert.includes(x))];
    } else angeklickt = markiert.includes(id) ? markiert.filter((x) => x !== id) : [...markiert, id];
    anker = id;
  }

  function ziehenAb(e: PointerEvent, id: string): void {
    if ((e.target as HTMLElement).closest("button") || stand === "ausgeblendet") return;
    const alle = markiert.includes(id) ? markiert : [id];
    ziehen.vonListe(e, alle, (ev) => klick(id, ev));
  }

  function einsetzenMarkierte(): void {
    const alle = markiert;
    angeklickt = [];
    void uebersicht.einsetzenAmZiel(alle);
  }

  async function sucheTaste(e: KeyboardEvent): Promise<void> {
    if (e.key !== "Enter" || !treffer) return;
    e.preventDefault();
    const feld = e.currentTarget as HTMLInputElement;
    const id = treffer;
    suche = "";
    await uebersicht.einsetzenAmZiel([id]);
    feld.focus();
  }
</script>

<section class="liste" class:ueber={ziehen.ueberListe} bind:this={wurzel} aria-label="Zeichen">
  <div class="kopf">
    <div class="reihe" data-tour="uebersicht-projekte">
      <strong class="breit">{anzahlProjekte === 1 ? "1 Projekt" : `${anzahlProjekte} Projekte`}</strong>
      <button onclick={projekte}>Projekte…</button>
    </div>
    <div class="reihe">
      <input type="search" class="breit" placeholder="Suchen, Enter setzt ein" aria-label="Zeichen suchen" bind:value={suche} onkeydown={sucheTaste} />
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
    <label class="reihe weiter">
      <span class="breit">Nach dem Einsetzen weiter</span>
      <select bind:value={uebersicht.richtung}>
        {#each RICHTUNGEN as r (r.id)}<option value={r.id}>{r.label}</option>{/each}
      </select>
    </label>
    <UebersichtAusblenden bind:stand {ids} auswahl={markiert} />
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
          {@const nr = markiert.indexOf(id)}
          <!-- Tastatur und Vorleseprogramme nutzen „Einsetzen“, Ziehen ist eine Abkuerzung -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="eintrag"
            class:fehlt
            class:s1={e.projekt.config.layout === "s1"}
            class:markiert={nr >= 0}
            class:treffer={id === treffer}
            onpointerdown={(ev) => ziehenAb(ev, id)}
          >
            <span class="mini">
              {#if nr >= 0}<i>{nr + 1}</i>{/if}
              <UebersichtBild eintrag={e} darstellung={e.projekt.config.layout === "s1" ? "exportiert" : "grafik"} />
            </span>
            <span class="name">
              {e.zeichen.name}
              {#if e.zeichen.text}<small>{e.zeichen.text}</small>{/if}
              {#if fehlt}<small class="rot">{uebersicht.info.grafik_fehlt}</small>{/if}
              {#if v.anzahl > 0}
                <button class="wo" onclick={() => uebersicht.zeige(id)} title="Auf dem Blatt zeigen">
                  ✓ {v.anzahl}× in {uebersicht.stand.bezeichnung} {v.koffer.join(", ")}
                </button>
              {:else if id === treffer}
                <small class="ok">Enter setzt es ein</small>
              {:else if !fehlt}
                <small>nicht platziert</small>
              {/if}
            </span>
            {#if stand === "ausgeblendet"}
              <button onclick={() => uebersicht.ausblenden([id], false)} aria-label="{e.zeichen.name} einblenden">Einblenden</button>
            {:else}
              <button
                onclick={() => void uebersicht.einsetzenAmZiel([id])}
                title={uebersicht.ziel ? "In die ausgewählte Zelle einsetzen" : "In die erste freie Zelle einsetzen"}
                aria-label="{e.zeichen.name} einsetzen">Einsetzen</button
              >
            {/if}
            {#if e.projekt.herkunft === "vorlagen"}
              <button
                class="weg"
                onclick={() => void uebersicht.zeichenEntfernen(id)}
                title="Aus der Liste entfernen"
                aria-label="{e.zeichen.name} aus der Liste entfernen">✕</button
              >
            {:else if v.anzahl === 0 && stand !== "ausgeblendet"}
              <button
                class="weg"
                onclick={() => uebersicht.ausblenden([id], true)}
                title="In der Liste ausblenden"
                aria-label="{e.zeichen.name} ausblenden">✕</button
              >
            {/if}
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
  {#if markiert.length > 0 && stand !== "ausgeblendet"}
    <div class="auswahl">
      <button class="primary breit" onclick={einsetzenMarkierte}>{markiert.length} Zeichen einsetzen</button>
      <button onclick={() => (angeklickt = [])}>Abwählen</button>
    </div>
  {/if}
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
  .eintrag.markiert {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .eintrag.treffer {
    border-color: var(--ok);
  }
  .auswahl {
    display: flex;
    gap: 6px;
    padding: 8px 10px;
    border-top: 1px solid var(--border);
  }
  .weiter {
    font-size: 13px;
  }
  .mini i {
    position: absolute;
    left: -5px;
    top: -5px;
    min-width: 20px;
    height: 20px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    font: 700 12px sans-serif;
    background: var(--accent);
    color: var(--accent-text);
  }
  .eintrag .wo {
    display: block;
    border: none;
    background: none;
    padding: 0;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--ok);
    text-align: left;
    white-space: normal;
    text-decoration: underline;
  }
  .mini {
    position: relative;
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
  .eintrag .weg {
    padding-inline: 6px;
    color: var(--muted);
  }
  .leer {
    padding: 14px 8px;
  }
  .leer p {
    margin: 0 0 10px;
  }
</style>
