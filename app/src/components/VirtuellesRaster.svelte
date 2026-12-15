<script lang="ts" generics="T">
  // Raster aus gleich grossen Kacheln, von dem nur die sichtbaren Zeilen (plus Puffer) im DOM
  // stehen. Bei Tausenden Vorlagen bleibt die Oberflaeche so beim Suchen, Scrollen und Zoomen
  // fluessig. Das Element scrollt selbst und fuellt die Hoehe seines Elternelements.
  import type { Snippet } from "svelte";

  let {
    eintraege,
    schluessel,
    minBreite,
    zusatzHoehe,
    kachel,
  }: {
    eintraege: T[];
    schluessel: (e: T) => string;
    /** Mindestbreite einer Kachel in px; die Spaltenzahl ergibt sich aus der verfuegbaren Breite. */
    minBreite: number;
    /** Hoehe einer Kachel ueber ihre Breite hinaus (quadratisches Bild + Namenszeilen), in px. */
    zusatzHoehe: number;
    kachel: Snippet<[T]>;
  } = $props();

  const LUECKE_PX = 8;
  const POLSTER_PX = 10;
  /** Zusaetzlich gerenderte Zeilen ober- und unterhalb des sichtbaren Bereichs. */
  const PUFFER_ZEILEN = 3;

  let element: HTMLDivElement | undefined = $state();
  let breite = $state(0);
  let hoehe = $state(0);
  let scrollOben = $state(0);

  const spalten = $derived(
    Math.max(1, Math.floor((breite - 2 * POLSTER_PX + LUECKE_PX) / (minBreite + LUECKE_PX))),
  );
  const kachelBreite = $derived(
    breite > 0 ? Math.max(minBreite, (breite - 2 * POLSTER_PX - (spalten - 1) * LUECKE_PX) / spalten) : minBreite,
  );
  const zeilenHoehe = $derived(kachelBreite + zusatzHoehe);
  const schritt = $derived(zeilenHoehe + LUECKE_PX);
  const zeilen = $derived(Math.ceil(eintraege.length / spalten));
  const gesamtHoehe = $derived(zeilen > 0 ? 2 * POLSTER_PX + zeilen * schritt - LUECKE_PX : 0);
  const ersteZeile = $derived(Math.max(0, Math.floor((scrollOben - POLSTER_PX) / schritt) - PUFFER_ZEILEN));
  const letzteZeile = $derived(Math.min(zeilen, Math.ceil((scrollOben + hoehe) / schritt) + PUFFER_ZEILEN));
  const sichtbar = $derived(eintraege.slice(ersteZeile * spalten, letzteZeile * spalten));

  // Neue Liste (andere Kategorie, andere Suche): wieder oben beginnen
  $effect(() => {
    void eintraege;
    if (element) {
      element.scrollTop = 0;
      scrollOben = 0;
    }
  });
</script>

<div
  class="raster"
  bind:this={element}
  bind:clientWidth={breite}
  bind:clientHeight={hoehe}
  onscroll={() => (scrollOben = element?.scrollTop ?? 0)}
>
  <div class="innen" style:height="{gesamtHoehe}px">
    <div
      class="zeilen"
      style:transform="translateY({POLSTER_PX + ersteZeile * schritt}px)"
      style:grid-template-columns="repeat({spalten}, {kachelBreite}px)"
      style:grid-auto-rows="{zeilenHoehe}px"
      style:gap="{LUECKE_PX}px"
      style:padding="0 {POLSTER_PX}px"
    >
      {#each sichtbar as e (schluessel(e))}
        {@render kachel(e)}
      {/each}
    </div>
  </div>
</div>

<style>
  .raster {
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
  }
  .innen {
    position: relative;
  }
  .zeilen {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    display: grid;
    will-change: transform;
  }
</style>
