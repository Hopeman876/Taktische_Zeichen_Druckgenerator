<script lang="ts">
  // Fenster mit zoom- und verschiebbarem Inhalt. Strg + Mausrad oder zwei Finger zoomen. Verschieben:
  // Rollbalken, Mausrad, ein Finger, mittlere Maustaste, Leertaste + Ziehen oder Ziehen neben den
  // Elementen mit `data-eigenes-ziehen`.
  import type { Snippet } from "svelte";
  import type { Zoom } from "../lib/zoom.svelte";

  let { zoom, breite, hoehe, rand = 24, fenster = $bindable(), zweiFinger, children }: {
    zoom: Zoom;
    /** Groesse des Inhalts bei 100 % in px. */
    breite: number;
    hoehe: number;
    /** Freier Rand beim Einpassen in px (beide Seiten zusammen). */
    rand?: number;
    fenster?: HTMLDivElement;
    /** Zwei Finger liegen auf: Ein begonnenes Ziehen soll enden. */
    zweiFinger?: () => void;
    children: Snippet;
  } = $props();

  const PASSEND_MIN = 0.2;
  /** Pixel des Mausrads fuer die doppelte Groesse (Touchpads melden viele kleine Schritte). */
  const RAD_VERDOPPLUNG_PX = 300;

  let inhalt: HTMLDivElement | undefined = $state();
  let fb = $state(0);
  let fh = $state(0);
  $effect(() => {
    zoom.fenster = fenster ?? null;
    zoom.inhalt = inhalt ?? null;
  });
  $effect(() => {
    if (fb && fh) zoom.passend = Math.max(PASSEND_MIN, Math.min((fb - rand) / breite, (fh - rand) / hoehe));
  });

  function rad(e: WheelEvent): void {
    if (!e.ctrlKey && !e.metaKey) return;
    e.preventDefault();
    const px = e.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? e.deltaY : e.deltaY * 33;
    void zoom.um(2 ** (-px / RAD_VERDOPPLUNG_PX), e.clientX, e.clientY);
  }

  // Zwei Finger -------------------------------------------------------------------------------
  let abstand = 0;
  const messen = (t: TouchList): number => Math.hypot(t[0].clientX - t[1].clientX, t[0].clientY - t[1].clientY);

  function fingerStart(e: TouchEvent): void {
    if (e.touches.length !== 2) return;
    abstand = messen(e.touches);
    zweiFinger?.();
  }

  function fingerZiehen(e: TouchEvent): void {
    if (e.touches.length !== 2 || abstand === 0) return;
    e.preventDefault();
    const neu = messen(e.touches);
    const [a, b] = [e.touches[0], e.touches[1]];
    void zoom.um(neu / abstand, (a.clientX + b.clientX) / 2, (a.clientY + b.clientY) / 2);
    abstand = neu;
  }

  // Mausrad und Finger muessen das Verhalten des Browsers unterbinden, dafuer nicht `passive`
  $effect(() => {
    const f = fenster;
    if (!f) return;
    f.addEventListener("wheel", rad, { passive: false });
    f.addEventListener("touchstart", fingerStart, { passive: true });
    f.addEventListener("touchmove", fingerZiehen, { passive: false });
    return () => {
      f.removeEventListener("wheel", rad);
      f.removeEventListener("touchstart", fingerStart);
      f.removeEventListener("touchmove", fingerZiehen);
    };
  });

  // Verschieben mit der Maus --------------------------------------------------------------------
  const MITTE = 1;
  let leertaste = $state(false);
  let zieht = $state(false);

  function taste(e: KeyboardEvent): void {
    if (e.code !== "Space") return;
    // In Feldern und auf Knoepfen behaelt die Leertaste ihre Aufgabe
    if ((e.target as HTMLElement).closest("input, textarea, select, button")) return;
    if (!fenster?.offsetParent) return;
    e.preventDefault();
    leertaste = true;
  }

  function beginnen(e: PointerEvent): void {
    if (e.pointerType !== "mouse" || !fenster) return;
    const daneben = !(e.target as HTMLElement).closest("[data-eigenes-ziehen]");
    if (e.button !== MITTE && !(e.button === 0 && (leertaste || daneben))) return;
    // Klick auf den Rollbalken
    const r = fenster.getBoundingClientRect();
    if (e.clientX > r.left + fenster.clientWidth || e.clientY > r.top + fenster.clientHeight) return;
    e.preventDefault();
    e.stopPropagation();
    fenster.setPointerCapture(e.pointerId);
    zieht = true;
  }

  function bewegen(e: PointerEvent): void {
    if (!zieht || !fenster) return;
    fenster.scrollLeft -= e.movementX;
    fenster.scrollTop -= e.movementY;
  }
</script>

<svelte:window
  onkeydown={taste}
  onkeyup={(e) => e.code === "Space" && (leertaste = false)}
  onblur={() => (leertaste = false)}
/>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="fenster"
  class:hand={leertaste}
  class:zieht
  bind:this={fenster}
  bind:clientWidth={fb}
  bind:clientHeight={fh}
  onpointerdowncapture={beginnen}
  onpointermove={bewegen}
  onpointerup={() => (zieht = false)}
  onpointercancel={() => (zieht = false)}
  onmousedown={(e) => e.button === MITTE && e.preventDefault()}
>
  <div class="platz" bind:this={inhalt} style:width="{breite * zoom.massstab}px" style:height="{hoehe * zoom.massstab}px">
    {@render children()}
  </div>
</div>

<style>
  .fenster {
    flex: 1;
    min-height: 0;
    min-width: 0;
    overflow: auto;
    display: flex;
    background: light-dark(#dfe3e8, #0f1216);
    /* Zwei Finger zoomen das Blatt, nicht die ganze Seite */
    touch-action: pan-x pan-y;
  }
  .platz {
    margin: auto;
    flex: none;
    position: relative;
  }
  .hand,
  .hand :global(*) {
    cursor: grab !important;
  }
  .zieht,
  .zieht :global(*) {
    cursor: grabbing !important;
  }
</style>
