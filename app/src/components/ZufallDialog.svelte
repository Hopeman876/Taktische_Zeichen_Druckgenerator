<script lang="ts">
  // Zufallsauswahl fuer die Spiele: Ordner ankreuzen, Anzahl vorgeben, Zeichen werden zufaellig
  // gezogen und der Auswahl hinzugefuegt (oder ersetzen sie).
  import { spiel, vorlagenSchluessel, zufallsAuswahl, type Verteilung } from "../lib/spiel.svelte";
  import { store } from "../lib/store.svelte";
  import type { Kategorie, VorlageInfo } from "../lib/types";

  let { schliessen }: { schliessen: () => void } = $props();

  /** Einrueckung je Ordnerebene im Baum (px). */
  const EINRUECKUNG_PX = 18;

  interface Knoten {
    k: Kategorie;
    tiefe: number;
    /** Pfade dieses Ordners und aller Unterordner. */
    teilbaum: string[];
  }

  function teilbaum(k: Kategorie): string[] {
    return [k.pfad, ...k.unterkategorien.flatMap(teilbaum)];
  }

  function alleKnoten(k: Kategorie, tiefe = 0): Knoten[] {
    return [{ k, tiefe, teilbaum: teilbaum(k) }, ...k.unterkategorien.flatMap((u) => alleKnoten(u, tiefe + 1))];
  }

  const knoten = $derived(store.katalog ? alleKnoten(store.katalog) : []);

  // Ordnerauswahl und Verteilung bleiben bis zum Neustart der App erhalten (im Spielzustand)
  const gewaehlt = $derived(new Set(spiel.zufallOrdner));
  let aufgeklappt = $state(new Set<string>(store.katalog ? [store.katalog.pfad] : []));

  /** Sichtbar sind Knoten, deren Vorfahren alle aufgeklappt sind. */
  const sichtbar = $derived.by(() => {
    const ergebnis: Knoten[] = [];
    let verborgenAb = Infinity; // Tiefe, ab der Knoten unter einem zugeklappten Ordner liegen
    for (const n of knoten) {
      if (n.tiefe > verborgenAb) continue;
      verborgenAb = Infinity;
      ergebnis.push(n);
      if (n.k.unterkategorien.length > 0 && !aufgeklappt.has(n.k.pfad)) verborgenAb = n.tiefe;
    }
    return ergebnis;
  });

  function zustand(n: Knoten): "an" | "teil" | "aus" {
    const an = n.teilbaum.filter((p) => gewaehlt.has(p)).length;
    return an === 0 ? "aus" : an === n.teilbaum.length ? "an" : "teil";
  }

  function umschalten(n: Knoten): void {
    const neu = new Set(gewaehlt);
    if (zustand(n) === "an") n.teilbaum.forEach((p) => neu.delete(p));
    else n.teilbaum.forEach((p) => neu.add(p));
    spiel.zufallOrdner = [...neu];
  }

  function klappen(pfad: string): void {
    const neu = new Set(aufgeklappt);
    if (neu.has(pfad)) neu.delete(pfad);
    else neu.add(pfad);
    aufgeklappt = neu;
  }

  // ---------------------------------------------------------------------------------------------
  // Anzahl, Modus, Ziehen
  // ---------------------------------------------------------------------------------------------

  type Modus = "ergaenzen" | "ersetzen";
  let modus = $state<Modus>(spiel.auswahl.length > 0 ? "ergaenzen" : "ersetzen");
  let anzahl = $state(Math.max(1, spiel.anzahl - spiel.auswahl.length));

  function modusSetzen(m: Modus): void {
    modus = m;
    anzahl = m === "ersetzen" ? spiel.anzahl : Math.max(1, spiel.anzahl - spiel.auswahl.length);
  }

  /** Ein Topf je angekreuztem Ordner mit eigenen Vorlagen (Unterordner sind eigene Toepfe). */
  const toepfe = $derived(knoten.filter((n) => gewaehlt.has(n.k.pfad) && n.k.vorlagen.length > 0).map((n) => n.k.vorlagen));
  const ausgeschlossen = $derived(
    modus === "ergaenzen" ? new Set(spiel.auswahl.map((z) => vorlagenSchluessel(z.info))) : new Set<string>(),
  );
  const verfuegbar = $derived.by(() => {
    const s = new Set<string>();
    for (const t of toepfe) for (const v of t) s.add(vorlagenSchluessel(v));
    let n = s.size;
    for (const k of ausgeschlossen) if (s.has(k)) n--;
    return n;
  });
  const anzahlGueltig = $derived(Number.isInteger(anzahl) && anzahl >= 1);

  function ziehen(): void {
    if (!anzahlGueltig || verfuegbar === 0) return;
    const neu: VorlageInfo[] = zufallsAuswahl(toepfe, anzahl, spiel.zufallVerteilung, ausgeschlossen);
    if (modus === "ersetzen") spiel.leeren();
    neu.forEach((v) => spiel.hinzufuegen(v));
    if (spiel.auswahl.length > spiel.anzahl) {
      spiel.anzahl = spiel.auswahl.length;
      spiel.anzahlManuell = true;
    }
    schliessen();
  }

  const VERTEILUNGEN: { id: Verteilung; label: string; titel: string }[] = [
    { id: "zufaellig", label: "Rein zufällig", titel: "Alle Zeichen in einem Topf – große Ordner liefern mehr Zeichen" },
    { id: "gleichmaessig", label: "Gleichmäßig", titel: "Reihum aus jedem angekreuzten Ordner mit Zeichen etwa gleich viele" },
  ];
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape" && !store.rueckfrage) schliessen();
  }}
/>

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="zufall-titel">
    <header>
      <h3 id="zufall-titel">Zeichen zufällig auswählen</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>

    <div class="baum-kopf">
      <strong>Ordner</strong>
      <span class="muted">aus denen gezogen wird</span>
      <span class="spacer"></span>
      <button class="ghost" onclick={() => (spiel.zufallOrdner = knoten.map((n) => n.k.pfad))}>Alle</button>
      <button class="ghost" onclick={() => (spiel.zufallOrdner = [])}>Keine</button>
    </div>
    <div class="baum">
      {#each sichtbar as n (n.k.pfad)}
        {@const z = zustand(n)}
        <div class="knoten" style:padding-left="{n.tiefe * EINRUECKUNG_PX}px">
          {#if n.k.unterkategorien.length > 0}
            <button
              class="ghost klapp"
              onclick={() => klappen(n.k.pfad)}
              aria-label="{aufgeklappt.has(n.k.pfad) ? 'Zuklappen' : 'Aufklappen'}: {n.k.name}"
              aria-expanded={aufgeklappt.has(n.k.pfad)}
            >
              {aufgeklappt.has(n.k.pfad) ? "▾" : "▸"}
            </button>
          {:else}
            <span class="klapp"></span>
          {/if}
          <label>
            <input type="checkbox" checked={z === "an"} indeterminate={z === "teil"} onchange={() => umschalten(n)} />
            {n.k.name}
            <span class="muted">({n.k.anzahl_gesamt})</span>
          </label>
        </div>
      {/each}
    </div>

    <div class="optionen">
      <div class="zeile">
        <span class="beschriftung">Auswahl</span>
        <div class="segment" role="group" aria-label="Bestehende Auswahl">
          <button
            class:aktiv={modus === "ergaenzen"}
            onclick={() => modusSetzen("ergaenzen")}
            title="Bisherige Auswahl behalten und zufällige Zeichen hinzufügen"
          >
            Ergänzen
          </button>
          <button
            class:aktiv={modus === "ersetzen"}
            onclick={() => modusSetzen("ersetzen")}
            title="Bisherige Auswahl verwerfen und neu ziehen"
          >
            Ersetzen
          </button>
        </div>
        <span class="muted">bisher {spiel.auswahl.length} gewählt</span>
      </div>
      <div class="zeile">
        <span class="beschriftung">Verteilung</span>
        <div class="segment" role="group" aria-label="Verteilung auf die Ordner">
          {#each VERTEILUNGEN as v (v.id)}
            <button class:aktiv={spiel.zufallVerteilung === v.id} onclick={() => (spiel.zufallVerteilung = v.id)} title={v.titel}>
              {v.label}
            </button>
          {/each}
        </div>
      </div>
      <label class="zeile">
        <span class="beschriftung">Anzahl</span>
        <input type="number" min="1" step="1" bind:value={anzahl} />
        <span class="muted">von {verfuegbar} verfügbaren Zeichen</span>
      </label>
      {#if anzahlGueltig && verfuegbar > 0 && anzahl > verfuegbar}
        <div class="hinweis">Es sind nur {verfuegbar} Zeichen verfügbar – es werden alle genommen.</div>
      {/if}
    </div>

    <footer>
      <span class="spacer"></span>
      <button onclick={schliessen}>Abbrechen</button>
      <button class="primary" onclick={ziehen} disabled={!anzahlGueltig || verfuegbar === 0}>Zufällig auswählen</button>
    </footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 20;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  header,
  footer,
  .baum-kopf {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
  }
  header {
    border-bottom: 1px solid var(--border);
  }
  footer {
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .baum {
    flex: 1;
    min-height: 160px;
    overflow: auto;
    margin: 0 16px;
    padding: 4px 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .knoten {
    display: flex;
    align-items: center;
    gap: 2px;
    min-height: 26px;
  }
  .knoten label {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .klapp {
    width: 24px;
    flex: none;
    padding: 0;
    text-align: center;
  }
  .optionen {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 16px;
  }
  .zeile {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .beschriftung {
    width: 80px;
    font-weight: 600;
  }
  .zeile input[type="number"] {
    width: 80px;
  }
  .segment {
    display: flex;
  }
  .segment button {
    border-radius: 0;
    margin-left: -1px;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
    margin-left: 0;
  }
  .segment button:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
</style>
