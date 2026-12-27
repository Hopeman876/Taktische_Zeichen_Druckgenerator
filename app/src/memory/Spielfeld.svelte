<script lang="ts">
  // Gemeinsames Kartenfeld fuer Leitung und Mitspieler. Verdeckte Karten tragen eine Nummer (zum
  // Ansagen, wenn die Leitung aufdeckt); gefundene Paare haben einen Rahmen in der Farbe der Partei.
  import { parteiFarbe, parteiName, type Motive, type RundeZeile } from "../lib/memory";
  import Kartenbild from "./Kartenbild.svelte";

  let {
    runde,
    motive,
    waehlbar,
    aufdecken,
    maxHoehe,
  }: {
    runde: RundeZeile;
    motive: Motive;
    /** Verdeckte Karten lassen sich antippen. */
    waehlbar: boolean;
    aufdecken: (karte: number) => void;
    /** Hoehe, in die das ganze Feld passen soll (CSS-Laenge, z. B. Beamer). */
    maxHoehe?: string;
  } = $props();

  /** Verhaeltnis Breite zu Hoehe des Feldes: am Telefon hoch, sonst quer. */
  const VERHAELTNIS_HOCH = 0.75;
  const VERHAELTNIS_QUER = 1.9;
  /** Beamer (mit Hoehengrenze): neben dem Feld steht noch die Seitenleiste. */
  const VERHAELTNIS_BEAMER = 1.3;
  const SPALTEN_MIN = 4;
  const SPALTEN_HOCH_MAX = 5;
  const SCHMAL_PX = 600;

  let breite = $state(0);
  const spalten = $derived.by(() => {
    const n = runde.karten.length;
    const quer = breite > SCHMAL_PX;
    const verhaeltnis = !quer ? VERHAELTNIS_HOCH : maxHoehe ? VERHAELTNIS_BEAMER : VERHAELTNIS_QUER;
    const s = Math.ceil(Math.sqrt(n * verhaeltnis));
    // Eine Spalte weniger, wenn das Feld dann ohne Luecke aufgeht
    if (quer && s > SPALTEN_MIN && n % s !== 0 && n % (s - 1) === 0) return s - 1;
    return Math.max(Math.min(SPALTEN_MIN, n), quer ? s : Math.min(SPALTEN_HOCH_MAX, s));
  });
  const reihen = $derived(Math.ceil(runde.karten.length / spalten));
</script>

<div class="rahmen" bind:clientWidth={breite}>
  <div
    class="feld"
    style:grid-template-columns="repeat({spalten}, minmax(0, 1fr))"
    style:max-width={maxHoehe ? `calc(${maxHoehe} * ${spalten / reihen})` : null}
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
          class:daneben={k.partei === null && runde.wartet}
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
  .feld {
    display: grid;
    gap: clamp(4px, 1.2cqw, 10px);
    margin: 0 auto;
  }
  .karte {
    container-type: inline-size;
    position: relative;
    aspect-ratio: 1;
    min-width: 0;
    padding: 0;
    border-radius: 10px;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .zu {
    background: #00467f;
    border: 3px solid #fff;
    outline: 1px solid var(--border);
    color: #fff;
    font-weight: 700;
    touch-action: manipulation;
  }
  .nummer {
    font-size: clamp(18px, 22cqw, 56px);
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
    border: 4px solid var(--farbe, #f0c060);
    animation: aufdecken 0.22s ease-out;
  }
  .gefunden {
    opacity: 0.72;
  }
  .daneben {
    border-color: #b42318;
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
