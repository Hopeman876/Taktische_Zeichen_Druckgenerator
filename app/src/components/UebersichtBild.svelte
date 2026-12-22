<script lang="ts" module>
  import { api } from "../lib/api";

  /** Geladene Bilder: Grafik je Pfad, Schildabbild je Zeichen und Einstellungen. */
  const cache = new Map<string, Promise<string>>();
  const CACHE_MAX = 600;

  function hole(schluessel: string, laden: () => Promise<string>): Promise<string> {
    let p = cache.get(schluessel);
    if (!p) {
      if (cache.size >= CACHE_MAX) cache.delete(cache.keys().next().value!);
      p = laden();
      cache.set(schluessel, p);
      p.catch(() => cache.delete(schluessel));
    }
    return p;
  }
</script>

<script lang="ts">
  // Bild eines Zeichens der Uebersicht: nur die Grafik oder das ganze Schild wie exportiert.
  import type { Darstellung, DruckConfig, ZeichenSpec } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import type { ZeichenEintrag } from "../lib/uebersicht.svelte";

  let {
    eintrag,
    darstellung = "grafik",
    px = 160,
    sofort = false,
  }: {
    eintrag: ZeichenEintrag;
    darstellung?: Darstellung;
    /** Gewuenschte Kantenlaenge; wird auf Stufen gerundet, damit der Cache greift. */
    px?: number;
    /** Gleich laden statt erst, wenn das Bild sichtbar wird. */
    sofort?: boolean;
  } = $props();

  const STUFEN = [96, 160, 256, 384, 512];

  let element: HTMLSpanElement | undefined = $state();
  let sichtbar = $state(false);
  let bild = $state<string | null>(null);
  let fehler = $state(false);

  const stufe = $derived(STUFEN.find((s) => s >= px * (window.devicePixelRatio || 1)) ?? STUFEN[STUFEN.length - 1]);
  const status = $derived(uebersicht.status.get(eintrag.zeichen.id));

  $effect(() => {
    if (!element || sofort) return;
    const obs = new IntersectionObserver((e) => {
      if (e.some((x) => x.isIntersecting)) {
        sichtbar = true;
        obs.disconnect();
      }
    });
    obs.observe(element);
    return () => obs.disconnect();
  });

  /** Fertiges Schild: ohne Beschnittzugabe, wie auf dem Uebersichtsblatt. */
  function ohneBeschnitt(c: DruckConfig): DruckConfig {
    return {
      ...c,
      s2: { ...c.s2, beschnitt_mm: 0 },
      s1: { ...c.s1, groesse: { ...c.s1.groesse, beschnitt_mm: 0 } },
    };
  }

  $effect(() => {
    if ((!sichtbar && !sofort) || !status) return;
    const { zeichen, projekt } = eintrag;
    fehler = false;
    let laeuft: Promise<string>;
    if (zeichen.vorlage.art === "datei") {
      const pfad = status.pfad;
      if (status.fehlt || !pfad) {
        bild = null;
        return;
      }
      if (darstellung !== "exportiert") laeuft = hole(`${stufe}|${pfad}`, () => api.miniatur(pfad, stufe));
      else laeuft = schild(zeichen, { art: "datei", pfad }, projekt.config);
    } else laeuft = schild(zeichen, zeichen.vorlage, projekt.config);
    let aktuell = true;
    laeuft.then((b) => aktuell && (bild = b)).catch(() => aktuell && (fehler = true));
    return () => (aktuell = false);
  });

  function schild(z: ZeichenSpec, vorlage: ZeichenSpec["vorlage"], c: DruckConfig): Promise<string> {
    const { modus, text, grafik_position, grafik_max_mm, drei_zeilen } = z;
    const spec: ZeichenSpec = { vorlage, modus, text, grafik_position, grafik_max_mm, drei_zeilen };
    const config = ohneBeschnitt(c);
    return hole(JSON.stringify([stufe, spec, config]), async () => (await api.vorschau(spec, config, false, stufe)).bild);
  }
</script>

<span class="bild" bind:this={element}>
  {#if status?.fehlt || fehler}
    <b class="fehlt" title={uebersicht.info.grafik_fehlt}>?</b>
  {:else if bild}
    <img src={bild} alt="" draggable="false" />
  {/if}
</span>

<style>
  .bild {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    min-height: 0;
    min-width: 0;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    min-height: 0;
    pointer-events: none;
    -webkit-user-drag: none;
  }
  .fehlt {
    color: #b42318;
    font-size: 20px;
  }
</style>
