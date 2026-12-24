<script lang="ts">
  import { vorlagenSchluessel as schluessel } from "../lib/spiel.svelte";
  import { findeKategorie, store } from "../lib/store.svelte";
  import { filtereVorlagen, SUCHE_VERZOEGERUNG_MS } from "../lib/suche";
  import type { Kategorie, VorlageInfo } from "../lib/types";
  import Miniatur from "./Miniatur.svelte";
  import VirtuellesRaster from "./VirtuellesRaster.svelte";

  /** `schmal` = Telefon-Layout: Solange etwas angehakt ist, hakt auch das Antippen der Kachel an. */
  let { schmal }: { schmal: boolean } = $props();

  /** Hoehe einer Kachel ueber das quadratische Bild hinaus: Polster, Abstand, zwei Namenszeilen. */
  const KACHEL_ZUSATZ_PX = 34;

  /** Inhalt des Suchfelds (sofort sichtbar) und der verzoegert uebernommene Suchtext. */
  let eingabe = $state("");
  let suche = $state("");
  $effect(() => {
    const e = eingabe;
    const t = setTimeout(() => (suche = e), SUCHE_VERZOEGERUNG_MS);
    return () => clearTimeout(t);
  });

  // Zoom der Kacheln (gespeichert in settings.json -> oberflaeche.vorlagen_zoom)
  const ZOOM_MIN = 64;
  const ZOOM_MAX = 260;
  const ZOOM_SCHRITT = 16;
  const zoom = $derived(store.einstellungen?.oberflaeche.vorlagen_zoom ?? 104);

  function zoomSetzen(v: number): void {
    if (!store.einstellungen) return;
    store.einstellungen.oberflaeche.vorlagen_zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Math.round(v)));
    store.speichern();
  }

  /** Strg + Mausrad zoomt die Kacheln. */
  function rad(e: WheelEvent): void {
    if (!e.ctrlKey) return;
    e.preventDefault();
    zoomSetzen(zoom + (e.deltaY < 0 ? ZOOM_SCHRITT : -ZOOM_SCHRITT));
  }

  /** Vorlagen der gewaehlten Kategorie inkl. Unterkategorien. */
  function sammle(k: Kategorie | null): VorlageInfo[] {
    if (!k) return [];
    return [...k.vorlagen, ...k.unterkategorien.flatMap(sammle)];
  }

  const kategorie = $derived(
    store.kategoriePfad === "#blanko" ? (store.info?.blanko ?? null) : findeKategorie(store.katalog, store.kategoriePfad),
  );
  const alle = $derived(sammle(kategorie));
  const vorlagen = $derived(filtereVorlagen(alle, suche));

  const gewaehlt = $derived(store.ansicht?.art === "vorlage" ? schluessel(store.ansicht.vorlage) : null);

  // Mehrfachauswahl: bleibt beim Suchen und beim Wechsel der Kategorie erhalten
  const markiert = $derived(new Set(store.vorlagenMarkiert.map(schluessel)));
  /** Zuletzt angehakte Vorlage: Anfang des Bereichs beim Klick mit Umschalt. */
  let anker: string | null = null;

  /** Hakt eine Vorlage an oder ab; `bereich` hakt alles vom Anker bis zur Vorlage an. */
  function markieren(v: VorlageInfo, bereich: boolean): void {
    const k = schluessel(v);
    const von = bereich ? vorlagen.findIndex((x) => schluessel(x) === anker) : -1;
    const bis = vorlagen.findIndex((x) => schluessel(x) === k);
    if (von >= 0 && bis >= 0) {
      const neu = vorlagen.slice(Math.min(von, bis), Math.max(von, bis) + 1);
      store.vorlagenMarkiert = [...store.vorlagenMarkiert, ...neu.filter((x) => !markiert.has(schluessel(x)))];
      return;
    }
    store.vorlagenMarkiert = markiert.has(k)
      ? store.vorlagenMarkiert.filter((x) => schluessel(x) !== k)
      : [...store.vorlagenMarkiert, v];
    anker = k;
  }

  function kachelKlick(e: MouseEvent, v: VorlageInfo): void {
    if (e.ctrlKey || e.metaKey || e.shiftKey || (schmal && markiert.size > 0)) markieren(v, e.shiftKey);
    else void store.vorlageAnsehen(v);
  }
</script>

<section class="panel">
  <div class="panel-head">
    <h2>Vorlagen</h2>
    <span class="muted">{kategorie?.name ?? ""} · {vorlagen.length}</span>
    <span class="spacer"></span>
    <label class="zoom" title="Größe der Vorschaubilder (auch Strg + Mausrad)">
      <span aria-hidden="true">🔍</span>
      <input
        type="range"
        min={ZOOM_MIN}
        max={ZOOM_MAX}
        step="8"
        value={zoom}
        oninput={(e) => zoomSetzen(Number(e.currentTarget.value))}
        aria-label="Größe der Vorschaubilder"
      />
    </label>
    <input
      type="text"
      placeholder="Suchen…"
      bind:value={eingabe}
      onkeydown={(e) => e.key === "Enter" && (suche = eingabe)}
      aria-label="Vorlagen durchsuchen"
    />
    <button
      onclick={() => store.alleHinzufuegen(filtereVorlagen(alle, eingabe))}
      disabled={vorlagen.length === 0}
      title="Alle angezeigten Vorlagen mit Standard-Parametern zum Projekt hinzufügen"
    >
      Alle hinzufügen
    </button>
  </div>
  <div
    class="panel-body"
    {@attach (el) => {
      // nicht passiv, damit preventDefault das Seiten-Zoom des WebViews verhindert
      el.addEventListener("wheel", rad, { passive: false });
      return () => el.removeEventListener("wheel", rad);
    }}
  >
    {#if vorlagen.length === 0}
      <p class="muted leer">Keine Vorlagen in dieser Kategorie.</p>
    {:else}
      <VirtuellesRaster eintraege={vorlagen} {schluessel} minBreite={zoom} zusatzHoehe={KACHEL_ZUSATZ_PX}>
        {#snippet kachel(v: VorlageInfo)}
          {@const an = markiert.has(schluessel(v))}
          <div class="kachel">
            <button
              class="karte"
              class:gewaehlt={gewaehlt === schluessel(v)}
              class:markiert={an}
              onclick={(e) => kachelKlick(e, v)}
              title="{v.name} – Klick zeigt die Vorlage in der Vorschau, Strg + Klick wählt mehrere aus"
            >
              <Miniatur vorlage={v} px={zoom} />
              <span class="name">{v.name}</span>
              {#if v.format === "png" || v.format === "jpg"}<span class="format">{v.format.toUpperCase()}</span>{/if}
            </button>
            <button
              class="haken"
              class:an
              role="checkbox"
              aria-checked={an}
              aria-label="{v.name} auswählen"
              title="Auswählen, um mehrere Zeichen gemeinsam hinzuzufügen (Umschalt + Klick wählt einen Bereich)"
              onclick={(e) => markieren(v, e.shiftKey)}
            >
              <span aria-hidden="true">{an ? "✓" : ""}</span>
            </button>
          </div>
        {/snippet}
      </VirtuellesRaster>
    {/if}
  </div>
  {#if markiert.size > 0}
    <div class="auswahl">
      <strong>{markiert.size} ausgewählt</strong>
      <span class="spacer"></span>
      <button onclick={() => (store.vorlagenMarkiert = [])} title="Auswahl aufheben">Aufheben</button>
      <button
        class="primary"
        onclick={() => store.markierteHinzufuegen()}
        title="Ausgewählte Vorlagen mit Standard-Parametern zum Projekt hinzufügen"
      >
        {markiert.size} hinzufügen
      </button>
    </div>
  {/if}
</section>

<style>
  section {
    height: 100%;
  }
  input {
    width: 160px;
  }
  .leer {
    padding: 16px;
  }
  .zoom {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
  }
  .zoom input {
    width: 90px;
  }
  .panel-body {
    overflow: hidden;
  }
  .kachel {
    position: relative;
    min-width: 0;
  }
  .karte {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px;
    background: var(--panel-2);
    white-space: normal;
  }
  .karte.gewaehlt {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
  }
  .karte.markiert {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  /* Die Klickflaeche ist groesser als das sichtbare Kaestchen, damit sie am Telefon gut zu treffen ist */
  .haken {
    position: absolute;
    top: 0;
    left: 0;
    padding: 9px;
    border: none;
    background: none;
    line-height: 1;
  }
  .haken span {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    /* Kaestchen liegt auf dem immer weissen Vorschaubild */
    border: 1px solid #7a8594;
    border-radius: 4px;
    background: #fff;
    font-size: 13px;
    font-weight: 700;
  }
  .haken:hover span,
  .haken.an span {
    border-color: var(--accent);
  }
  .haken.an span {
    background: var(--accent);
    color: var(--accent-text);
  }
  .auswahl {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px 10px;
    border-top: 1px solid var(--border);
  }
  .name {
    font-size: 12px;
    line-height: 1.25;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    word-break: break-word;
  }
  .format {
    position: absolute;
    top: 8px;
    right: 8px;
    font-size: 10px;
    background: var(--accent);
    color: var(--accent-text);
    border-radius: 3px;
    padding: 0 4px;
  }
</style>
