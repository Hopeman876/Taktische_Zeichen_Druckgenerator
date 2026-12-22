<script lang="ts">
  // Uebersichtsblatt eines Koffers, massstaeblich gezeichnet. Masse kommen aus `geometrie`
  // (wie im Druck); Texte schrumpfen wie im Druck, bis sie passen.
  import { einpassen } from "../lib/uebersichtMasse";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { geometrie, schluessel, zelleBei } from "../lib/uebersicht";
  import { ziehen } from "../lib/uebersichtZiehen.svelte";
  import UebersichtBild from "./UebersichtBild.svelte";
  import type { Darstellung, Zelle } from "../lib/types";

  /** Zoom 1 = 100 %; `null` = ganzes Blatt einpassen. */
  let { zoom = null }: { zoom?: number | null } = $props();

  /** CSS-Pixel je mm. Das Blatt ist in dieser Groesse aufgebaut und wird als Ganzes skaliert. */
  const MM = 96 / 25.4;
  const RAND_PX = 24;
  const ZOOM_MIN = 0.2;
  /** Aufloesung der Bilder je mm Zellbreite, damit sie auch vergroessert scharf bleiben. */
  const BILD_FAKTOR = 1.5;

  let breite = $state(0);
  let hoehe = $state(0);
  let fenster: HTMLDivElement | undefined = $state();
  let raster: HTMLDivElement | undefined = $state();
  $effect(() => {
    ziehen.fenster = fenster ?? null;
    ziehen.raster = raster ?? null;
  });

  const k = $derived(uebersicht.koffer);
  const u = $derived(uebersicht.stand);
  const geo = $derived(geometrie(k, uebersicht.info));
  const z = $derived(
    zoom ?? Math.max(ZOOM_MIN, Math.min((breite - RAND_PX) / (geo.breite * MM), (hoehe - RAND_PX) / (geo.hoehe * MM))),
  );

  interface Feld {
    zeile: number;
    spalte: number;
    zelle: Zelle | null;
  }
  const felder = $derived.by((): Feld[] => {
    const liste: Feld[] = [];
    for (let zeile = 0; zeile < k.zeilen; zeile++)
      for (let spalte = 0; spalte < k.spalten; spalte++) {
        const zelle = zelleBei(k, zeile, spalte) ?? null;
        if (!zelle || (zelle.zeile === zeile && zelle.spalte === spalte)) liste.push({ zeile, spalte, zelle });
      }
    return liste;
  });

  const darstellungVon = (zelle: Zelle): Darstellung => zelle.darstellung ?? k.darstellung;
  const kopf = $derived(geo.masse.rand_mm * 0.7);
  const f = $derived(geo.masse.schrift_faktor);
</script>

<div class="fenster" bind:this={fenster} bind:clientWidth={breite} bind:clientHeight={hoehe}>
  <div class="platz" style:width="{geo.breite * MM * z}px" style:height="{geo.hoehe * MM * z}px">
    <div
      class="blatt"
      style:--z={z}
      style:width="{geo.breite * MM}px"
      style:height="{geo.hoehe * MM}px"
      style:font-family="'{u.schrift}', Arial, sans-serif"
    >
      <div
        class="kopf"
        style:left="{geo.rasterX * MM}px"
        style:top="{kopf * MM}px"
        style:width="{(geo.breite - 2 * geo.rasterX) * MM}px"
        style:height="{(geo.rasterY - uebersicht.info.zelle_innen_mm - kopf) * MM}px"
      >
        <div
          class="titel"
          style:color={k.ueberschrift_farbe}
          use:einpassen={{ pt: k.ueberschrift_pt, text: k.ueberschrift, stand: geo }}
        >
          <span>{k.ueberschrift}</span>
        </div>
        <div class="nummer">
          <b style:font-size="{12.5 * f}pt">{uebersicht.nummer(uebersicht.index)}</b>
          {#if k.eigentuemer_zeigen && u.eigentuemer.trim()}
            <span style:font-size="{10 * f}pt">{u.eigentuemer}</span>
          {/if}
        </div>
        {#if k.logo_zeigen && u.logo}
          <img
            src={u.logo}
            alt="Logo"
            style:max-width="{geo.masse.logo_mm[0] * MM}px"
            style:max-height="{geo.masse.logo_mm[1] * MM}px"
          />
        {/if}
      </div>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div
        class="raster"
        role="application"
        aria-label="Raster. Pfeiltasten bewegen die Auswahl, Entf leert die Zelle."
        tabindex="0"
        bind:this={raster}
        data-tour="uebersicht-blatt"
        style:left="{geo.rasterX * MM}px"
        style:top="{geo.rasterY * MM}px"
        style:width="{geo.zelleB * k.spalten * MM}px"
        style:height="{geo.zelleH * k.zeilen * MM}px"
        onpointerdown={(e) => ziehen.vonBlatt(e)}
      >
        {#each felder as x (`${uebersicht.index}:${x.zeile},${x.spalte}`)}
          {@const eintrag = x.zelle?.zeichen ? uebersicht.eintraege.get(x.zelle.zeichen) : undefined}
          {@const fehlt = uebersicht.fehlt(x.zelle?.zeichen ?? null)}
          {@const spalten = x.zelle?.spalten ?? 1}
          {@const zeilen = x.zelle?.zeilen ?? 1}
          <div
            class="zelle"
            class:belegt={!!x.zelle}
            class:fehlt
            class:gewaehlt={uebersicht.auswahl.has(schluessel(x.zeile, x.spalte))}
            class:gerueckt={uebersicht.markiert.has(schluessel(x.zeile, x.spalte))}
            title={eintrag?.zeichen.name}
            style:left="{x.spalte * geo.zelleB * MM}px"
            style:top="{x.zeile * geo.zelleH * MM}px"
            style:width="{spalten * geo.zelleB * MM + 1}px"
            style:height="{zeilen * geo.zelleH * MM + 1}px"
            style:padding="{uebersicht.info.zelle_innen_mm * MM}px"
          >
            {#if eintrag && fehlt}
              <div class="fehlt-text"><b>{uebersicht.info.grafik_fehlt}</b><span>{eintrag.zeichen.name}</span></div>
            {:else if eintrag && x.zelle}
              <div class="bild">
                <UebersichtBild
                  {eintrag}
                  darstellung={darstellungVon(x.zelle)}
                  px={spalten * geo.zelleB * MM * Math.max(z, 1) * BILD_FAKTOR}
                  sofort
                />
              </div>
            {/if}
            {#if x.zelle?.text}
              <div
                class="text"
                class:allein={!eintrag}
                style:font-family="'{x.zelle.schrift ?? u.schrift}', Arial, sans-serif"
                style:font-weight={x.zelle.fett ? 700 : 400}
                style:color={x.zelle.farbe}
                use:einpassen={{ pt: x.zelle.schrift_pt, text: x.zelle.text, stand: [geo, zeilen, spalten, !!eintrag, x.zelle.fett, x.zelle.schrift] }}
              >
                <span>{x.zelle.text}</span>
              </div>
            {/if}
            {#if eintrag && uebersicht.breite(eintrag.zeichen.id) > 1}<i class="s1">S1</i>{/if}
          </div>
        {/each}
        {#each ziehen.ziele as b, i (i)}
          <div
            class="ziel"
            class:konflikt={ziehen.konflikt}
            style:left="{b.spalte * geo.zelleB * MM}px"
            style:top="{b.zeile * geo.zelleH * MM}px"
            style:width="{b.spalten * geo.zelleB * MM}px"
            style:height="{b.zeilen * geo.zelleH * MM}px"
          ></div>
        {/each}
      </div>
    </div>
  </div>
</div>

{#if ziehen.geist}
  {@const g = ziehen.geist}
  {@const eintrag = g.id ? uebersicht.eintraege.get(g.id) : undefined}
  <div class="geist" style:left="{g.x + 12}px" style:top="{g.y + 12}px">
    {#if eintrag && !uebersicht.fehlt(g.id)}<UebersichtBild {eintrag} sofort />{:else}{g.text}{/if}
  </div>
{/if}

<style>
  .fenster {
    flex: 1;
    min-height: 0;
    min-width: 0;
    overflow: auto;
    display: flex;
    background: light-dark(#dfe3e8, #0f1216);
  }
  .platz {
    margin: auto;
    flex: none;
    position: relative;
  }
  .blatt {
    position: absolute;
    left: 0;
    top: 0;
    transform-origin: 0 0;
    transform: scale(var(--z));
    background: #fff;
    color: #111;
    line-height: 1.15;
    box-shadow: var(--shadow);
    -webkit-text-size-adjust: none;
    text-size-adjust: none;
  }
  .kopf {
    position: absolute;
    display: flex;
    align-items: center;
    gap: 11px;
  }
  .titel {
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    align-items: center;
    overflow: hidden;
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .nummer {
    display: grid;
    text-align: right;
    max-width: 40%;
    color: #000;
  }
  .kopf img {
    flex: none;
    object-fit: contain;
  }
  .raster {
    position: absolute;
    user-select: none;
    -webkit-user-select: none;
    outline: 0;
  }
  .zelle {
    position: absolute;
    border: 1px solid #222;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    text-align: center;
    cursor: pointer;
  }
  .belegt {
    cursor: grab;
  }
  .gewaehlt {
    box-shadow: inset 0 0 0 calc(3px / var(--z)) #1673c4;
    background: #e3f0fb;
    touch-action: none;
  }
  .gerueckt {
    box-shadow: inset 0 0 0 calc(4px / var(--z)) #e08a00;
    background: #fff1d6;
  }
  .fehlt {
    box-shadow: inset 0 0 0 2.5px #b42318;
  }
  .fehlt.gewaehlt {
    box-shadow:
      inset 0 0 0 2.5px #b42318,
      inset 0 0 0 calc(5px / var(--z)) #1673c4;
  }
  .raster:focus-visible .gewaehlt {
    outline: calc(2px / var(--z)) solid #00467f;
    outline-offset: calc(-2px / var(--z));
  }
  .bild {
    flex: 1;
    min-height: 0;
    width: 100%;
  }
  .fehlt-text {
    display: grid;
    gap: 2px;
    font-size: 9pt;
    overflow-wrap: anywhere;
  }
  .fehlt-text b {
    color: #b42318;
  }
  .text {
    flex: none;
    width: 100%;
    max-height: 50%;
    overflow: hidden;
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  .text > span {
    display: block;
  }
  .text.allein {
    max-height: 100%;
  }
  .s1 {
    position: absolute;
    left: 0;
    top: 0;
    font: 700 min(calc(11px / var(--z)), 22px) Arial;
    background: #5b2a86;
    color: #fff;
    padding: 0 calc(3px / var(--z));
  }
  .ziel {
    position: absolute;
    pointer-events: none;
    background: rgba(22, 115, 196, 0.28);
    border: calc(2px / var(--z)) dashed #1673c4;
  }
  .ziel.konflikt {
    background: rgba(208, 40, 27, 0.25);
    border-color: #d0281b;
  }
  .geist {
    position: fixed;
    z-index: 25;
    pointer-events: none;
    width: 84px;
    height: 60px;
    display: grid;
    place-items: center;
    background: #fff;
    color: #111;
    border: 2px solid #1673c4;
    border-radius: 6px;
    padding: 4px;
    font-size: 12px;
    font-weight: 600;
    text-align: center;
    overflow: hidden;
    box-shadow: var(--shadow);
  }
</style>
