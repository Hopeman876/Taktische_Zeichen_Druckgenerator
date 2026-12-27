<script lang="ts">
  // Gemeinsames Kartenfeld fuer Leitung und Mitspieler. Verdeckte Karten tragen eine Nummer (zum
  // Ansagen, wenn die Leitung aufdeckt); gefundene Paare haben einen Rahmen in der Farbe der Partei,
  // gerade aufgedeckte Karten einen dicken gelben.
  import { gezeigtesPaar, parteiFarbe, parteiName, type Motive, type RundeZeile } from "../lib/memory";
  import Kartenbild from "./Kartenbild.svelte";

  let {
    runde,
    motive,
    waehlbar,
    aufdecken,
    darunter = 0,
  }: {
    runde: RundeZeile;
    motive: Motive;
    /** Verdeckte Karten lassen sich antippen. */
    waehlbar: boolean;
    aufdecken: (karte: number) => void;
    /** So viel Platz (px) bleibt unter dem Feld frei, z. B. fuer die Rangliste. */
    darunter?: number;
  } = $props();

  const paar = $derived(gezeigtesPaar(runde));

  const LUECKE_PX = 6;
  /** Abstand zum unteren Rand. */
  const RAND_PX = 24;
  /** Kleiner wird keine Karte, sonst trifft man sie nicht mehr. */
  const KARTE_MIN_PX = 30;
  const KARTE_MAX_PX = 340;

  let rahmen: HTMLElement | undefined = $state();
  let breite = $state(0);
  let hoehe = $state(0);

  /** Platz bis zum unteren Rand des Fensters, unabhaengig davon, wie weit gescrollt ist. */
  function messen(): void {
    if (!rahmen) return;
    const sichtbar = document.documentElement.clientHeight;
    const rollend = rollenderBereich(rahmen);
    const oben = rahmen.getBoundingClientRect().top + (rollend?.scrollTop ?? window.scrollY);
    hoehe = sichtbar - oben - darunter - RAND_PX;
  }
  /** Bereich, in dem das Feld scrollt (die Seiten scrollen selbst, nicht das Fenster). */
  function rollenderBereich(el: HTMLElement): HTMLElement | null {
    for (let e = el.parentElement; e; e = e.parentElement) {
      if (/auto|scroll/.test(getComputedStyle(e).overflowY)) return e;
    }
    return null;
  }
  $effect(() => {
    void [breite, darunter];
    messen();
    // Aendert sich etwas ueber dem Feld (Schrift geladen, Hinweis), verschiebt sich sein Anfang
    const beobachter = new ResizeObserver(messen);
    if (rahmen?.parentElement) for (const e of rahmen.parentElement.children) if (e !== rahmen) beobachter.observe(e);
    const seite = rahmen?.closest("main, [role=dialog]");
    if (seite) for (const e of [seite, ...seite.children]) beobachter.observe(e);
    return () => beobachter.disconnect();
  });

  /** Aufteilung mit den groessten Karten, bei der alle auf einmal zu sehen sind. */
  const raster = $derived.by(() => {
    const n = runde.karten.length;
    let beste = { spalten: 1, karte: 0 };
    for (let spalten = 1; spalten <= n; spalten++) {
      const reihen = Math.ceil(n / spalten);
      const karte = Math.min(
        (breite - LUECKE_PX * (spalten - 1)) / spalten,
        (hoehe - LUECKE_PX * (reihen - 1)) / reihen,
        KARTE_MAX_PX,
      );
      if (karte > beste.karte) beste = { spalten, karte };
    }
    if (beste.karte >= KARTE_MIN_PX) return { ...beste, karte: Math.floor(beste.karte) };
    // Sehr kleines Fenster: lieber scrollen als unbedienbar kleine Karten
    const spalten = Math.max(1, Math.floor((breite + LUECKE_PX) / (KARTE_MIN_PX + LUECKE_PX)));
    return { spalten, karte: KARTE_MIN_PX };
  });
</script>

<svelte:window onresize={messen} />

<div class="rahmen" bind:this={rahmen} bind:clientWidth={breite}>
  <div
    class="feld"
    style:grid-template-columns="repeat({raster.spalten}, {raster.karte}px)"
    style:gap="{LUECKE_PX}px"
    style:--k="{raster.karte}px"
  >
    {#each runde.karten as k, i (i)}
      {#if k.zeichen === null}
        <button class="karte zu" disabled={!waehlbar} onclick={() => aufdecken(i)} aria-label="Karte {i + 1} aufdecken">
          <span class="nummer">{i + 1}</span>
        </button>
      {:else}
        {@const motiv = motive[k.zeichen]}
        <div
          class="karte auf"
          class:gefunden={k.partei !== null}
          class:aktuell={k.partei === null || k.zeichen === paar?.zeichen}
          style:--farbe={k.partei === null ? null : parteiFarbe(runde, k.partei)}
          title={k.partei === null ? null : `${motiv?.name ?? ""} – gefunden: ${parteiName(runde, k.partei)}`}
        >
          <Kartenbild {motiv} seite={k.seite} />
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .rahmen {
    min-width: 0;
  }
  .feld {
    display: grid;
    justify-content: center;
  }
  .karte {
    container-type: inline-size;
    position: relative;
    aspect-ratio: 1;
    min-width: 0;
    padding: 0;
    border-radius: clamp(4px, calc(var(--k) * 0.1), 14px);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .zu {
    background: #00467f;
    border: clamp(1px, calc(var(--k) * 0.03), 4px) solid #fff;
    outline: 1px solid var(--border);
    color: #fff;
    font-weight: 700;
    touch-action: manipulation;
  }
  .nummer {
    font-size: clamp(13px, 26cqw, 56px);
  }
  .zu:disabled {
    opacity: 1;
    cursor: default;
  }
  .zu:not(:disabled):hover,
  .zu:focus-visible {
    outline: 3px solid var(--warn);
  }
  .auf {
    background: #fff;
    border: clamp(2px, calc(var(--k) * 0.05), 9px) solid var(--farbe, var(--aktuell));
    animation: aufdecken 0.22s ease-out;
  }
  /* Nur den Inhalt abschwaechen, der Rahmen zeigt kraeftig, wem das Paar gehoert */
  .gefunden:not(.aktuell) :global(img),
  .gefunden:not(.aktuell) :global(.name) {
    opacity: 0.65;
  }
  /* Dunkle Kante, damit sich Gelb auch von der weissen Karte und vom hellen Grund abhebt */
  .aktuell {
    border-width: clamp(4px, calc(var(--k) * 0.09), 18px);
    box-shadow: 0 0 0 2px var(--aktuell-kante);
    z-index: 1;
  }
  @keyframes aufdecken {
    from {
      transform: rotateY(80deg);
    }
    to {
      transform: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .auf {
      animation: none;
    }
  }
</style>
