<script lang="ts">
  // Einfuehrungstour: hebt nacheinander Bereiche hervor (data-tour="...") und erklaert sie.
  import { onDestroy, onMount, untrack } from "svelte";
  import { spiel } from "../lib/spiel.svelte";
  import { store } from "../lib/store.svelte";
  import type { TourDialog, TourSchritt } from "../lib/tour";
  import { tourBeispiele } from "../lib/tourBeispiele";
  import { beispieleEinsetzen } from "../lib/tourVorbereitung";
  import BingoSitzungen from "./BingoSitzungen.svelte";
  import { beispielZeichen, bingoBeispiel, memoryBeispiel, schiffeBeispiel, sitzungenBeispiel } from "../lib/tourBeispielSeiten";
  import type { BingoZeichen } from "../lib/bingo";
  import BingoLeitung from "../bingo/BingoLeitung.svelte";
  import MemoryLeitung from "../memory/MemoryLeitung.svelte";
  import SchiffeLeitung from "../schiffe/SchiffeLeitung.svelte";

  let {
    ende,
    dialogSetzen = () => {},
    schritte: alleSchritte,
  }: {
    ende: () => void;
    /** Oeffnet den Dialog eines Schritts bzw. schliesst ihn (null), wenn der Schritt keinen braucht. */
    dialogSetzen?: (d: TourDialog | null) => void;
    schritte: TourSchritt[];
  } = $props();

  /** Unter dieser Fensterbreite liegt die Karte ueber die ganze Breite unten (wie das Telefon-Layout). */
  const SCHMAL_PX = 760;

  // Schritte zu Funktionen, die es hier nicht gibt, fallen weg (einmal beim Start)
  const startSchmal = window.innerWidth <= SCHMAL_PX;
  const onlineBingo = store.info?.online_bingo ?? false;
  const onlineSchiffe = store.info?.online_schiffe ?? false;
  const onlineMemory = store.info?.online_memory ?? false;
  const liste = $derived(
    alleSchritte.filter(
      (s) =>
        (!s.nur || (s.nur === "telefon") === startSchmal) &&
        (!s.nurOnlineBingo || onlineBingo) &&
        (!s.nurOnlineSchiffe || onlineSchiffe) &&
        (!s.nurOnlineMemory || onlineMemory) &&
        (!s.nurOnlineSpiel || onlineBingo || onlineSchiffe || onlineMemory),
    ),
  );

  /** Spaetere zweite Messung: Bilder der Beispielseiten veraendern das Layout noch. */
  const NACHMESSEN_MS = 400;
  /** Abstand der Karte zum Fensterrand. */
  const RAND_PX = 16;
  const KARTE_BREITE_PX = 380;
  const SCHMAL_RAND_PX = 8;

  /** Feldgroesse beim Bingo, fuer die die Beispielzeichen der Tour reichen. */
  const TOUR_BINGO_FELD = 3;

  /** Ecke der Karte. Sie liegt unten, damit die Knoepfe an derselben Stelle bleiben (Telefon: siehe `oben`). */
  type Seite = "rechts" | "links";

  let index = $state(0);
  let rechteck = $state<DOMRect | null>(null);
  let karteEl: HTMLDivElement | undefined = $state();
  let karteHoehe = $state(0);
  let seite = $state<Seite>("rechts");
  let fensterBreite = $state(window.innerWidth);
  /** Telefon: Karte liegt oben, weil sie unten das Ziel verdecken wuerde. */
  let oben = $state(false);

  const schritt = $derived(liste[index]);
  const letzter = $derived(index === liste.length - 1);
  const schmal = $derived(fensterBreite < SCHMAL_PX);
  const breite = $derived(schmal ? fensterBreite - 2 * SCHMAL_RAND_PX : KARTE_BREITE_PX);
  const links = $derived(
    schmal ? SCHMAL_RAND_PX : seite === "rechts" ? fensterBreite - KARTE_BREITE_PX - RAND_PX : RAND_PX,
  );

  /** Flaeche, die das Ziel und die Karte in der Ecke `s` gemeinsam bedecken. */
  function ueberdeckung(r: DOMRect, s: Seite, kh: number, vw: number, vh: number): number {
    const kl = s === "rechts" ? vw - KARTE_BREITE_PX - RAND_PX : RAND_PX;
    const ko = vh - RAND_PX - kh;
    const b = Math.max(0, Math.min(r.right, kl + KARTE_BREITE_PX) - Math.max(r.left, kl));
    const h = Math.max(0, Math.min(r.bottom, vh - RAND_PX) - Math.max(r.top, ko));
    return b * h;
  }

  /** Telefon: Liegt mehr als die Haelfte des Ziels unter der Karte unten, waehrend oben Platz ist? */
  function untenVerdeckt(r: DOMRect): boolean {
    const kh = karteEl?.offsetHeight ?? 0;
    const karteOben = window.innerHeight - SCHMAL_RAND_PX - kh;
    return r.bottom - karteOben > r.height / 2 && r.top >= SCHMAL_RAND_PX + kh;
  }

  function messen(): void {
    fensterBreite = window.innerWidth;
    const el = schritt.ziel ? document.querySelector(`[data-tour="${schritt.ziel}"]`) : null;
    if (el) {
      // Beispielseiten: Ziel nach oben, darunter ist Platz fuer die Karte (Rand unten auf der Seite)
      el.scrollIntoView({ block: schritt.seite ? "start" : "nearest", behavior: "instant" });
    }
    rechteck = el ? el.getBoundingClientRect() : null;
    oben = schmal && rechteck !== null && untenVerdeckt(rechteck);
    if (!rechteck || schmal) return;
    // Die Karte wechselt nur dann die Ecke, wenn sie dort weniger vom Ziel verdeckt
    const kh = karteEl?.offsetHeight ?? 0;
    const andere: Seite = seite === "rechts" ? "links" : "rechts";
    const hier = ueberdeckung(rechteck, seite, kh, fensterBreite, window.innerHeight);
    if (hier > 0 && ueberdeckung(rechteck, andere, kh, fensterBreite, window.innerHeight) < hier) seite = andere;
  }

  // Beispielzeichen: fuellen eine leere Auswahl waehrend der Tour und die Beispielseiten.
  // Beim Ende stehen Auswahl und Spielart wieder wie vorher.
  const vorher = {
    auswahl: spiel.auswahl,
    art: spiel.art,
    bereich: spiel.bereich,
    appBereich: store.bereich,
    startseite: store.startseite,
    bingoFeld: store.config.spiel.bingo_feld,
  };
  /** Zeichen mit Bildern fuer die Beispielseiten der Online-Spiele. */
  let seitenZeichen = $state.raw<BingoZeichen[]>([]);
  let gefuellt = false;
  let vorbei = false;
  /** Stellt Katalog, Vorschau und Auftrag nach der Tour wieder her. */
  let wiederherstellen = (): void => {};

  onMount(() => {
    tourBeispiele(store.katalog).then((b) => {
      if (vorbei) return;
      wiederherstellen = beispieleEinsetzen(
        b,
        liste.some((s) => s.ziel === "auftrag" || s.dialog === "export" || s.dialog === "einstellungen"),
      );
      if (liste.some((s) => s.seite)) {
        beispielZeichen(b).then((z) => {
          if (!vorbei) seitenZeichen = z;
        });
      }
      if (vorbei || b.length === 0 || spiel.auswahl.length > 0) return;
      spiel.auswahl = b.map((info) => ({ info, name: "" }));
      gefuellt = true;
      store.config.spiel.bingo_feld = TOUR_BINGO_FELD;
    });
  });

  onDestroy(() => {
    vorbei = true;
    wiederherstellen();
    if (gefuellt) {
      spiel.auswahl = vorher.auswahl;
      store.config.spiel.bingo_feld = vorher.bingoFeld;
    }
    spiel.art = vorher.art;
    spiel.bereich = vorher.bereich;
    store.bereich = vorher.appBereich;
    store.startseite = vorher.startseite;
  });

  $effect(() => {
    void index;
    void karteEl;
    const dialog = schritt.dialog ?? null;
    untrack(() => dialogSetzen(dialog));
    void seitenZeichen;
    store.startseite = schritt.startseite ?? vorher.startseite;
    if (schritt.spielart && spiel.art !== schritt.spielart) spiel.art = schritt.spielart;
    if (schritt.bereich) spiel.bereich = schritt.bereich;
    if (schritt.appBereich) store.bereich = schritt.appBereich;
    // nach dem Rendern messen (zwei Frames, damit ein gerade geoeffneter Dialog schon steht)
    requestAnimationFrame(() => requestAnimationFrame(messen));
    const nachher = setTimeout(messen, NACHMESSEN_MS);
    return () => clearTimeout(nachher);
  });

  function beenden(): void {
    dialogSetzen(null);
    ende();
  }

  function taste(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      // Escape beendet nur die Tour, nicht auch den Dialog darunter
      e.stopImmediatePropagation();
      beenden();
    }
    else if (e.key === "ArrowRight" && !letzter) index++;
    else if (e.key === "ArrowLeft" && index > 0) index--;
  }
</script>

<svelte:window onresize={messen} onkeydowncapture={taste} />

{#if schritt.seite === "sitzungen"}
  <!-- Uebersicht der Spielsitzungen mit Beispielsitzungen; nur zum Ansehen -->
  <div class="beispiel-dialog" inert>
    <BingoSitzungen schliessen={() => {}} beispiel={sitzungenBeispiel()} />
  </div>
{:else if schritt.seite && seitenZeichen.length > 0}
  <!-- Echte Leitungsseite mit Beispieldaten; nur zum Ansehen, Bedienung gesperrt -->
  <div class="beispiel-seite" inert style:padding-bottom="{karteHoehe + 2 * RAND_PX}px">
    <div class="beispiel-hinweis">Beispielansicht der Spielleitung</div>
    {#key schritt.seite}
      {#if schritt.seite.startsWith("bingo")}
        <BingoLeitung token="" beispiel={bingoBeispiel(schritt.seite, seitenZeichen)} />
      {:else if schritt.seite === "memory-runde"}
        <MemoryLeitung token="" beispiel={memoryBeispiel(seitenZeichen)} />
      {:else}
        <SchiffeLeitung
          token=""
          beispiel={schiffeBeispiel(seitenZeichen)}
          historieOffen={schritt.seite === "schiffe-historie"}
        />
      {/if}
    {/key}
  </div>
{/if}

<div class="tour" role="dialog" aria-modal="true" aria-labelledby="tour-titel">
  {#if rechteck}
    <div
      class="spot"
      style:left="{rechteck.left - 4}px"
      style:top="{rechteck.top - 4}px"
      style:width="{rechteck.width + 8}px"
      style:height="{rechteck.height + 8}px"
    ></div>
  {:else}
    <div class="abdunkeln"></div>
  {/if}
  <div
    class="karte"
    bind:this={karteEl}
    bind:offsetHeight={karteHoehe}
    style:left="{links}px"
    style:top={oben ? `${SCHMAL_RAND_PX}px` : null}
    style:bottom={oben ? null : `${schmal ? SCHMAL_RAND_PX : RAND_PX}px`}
    style:width="{breite}px"
  >
    <div class="schritt muted">Schritt {index + 1} von {liste.length}</div>
    <h3 id="tour-titel">{schritt.titel}</h3>
    <p>{schritt.text}</p>
    <div class="knoepfe">
      <button class="ghost" onclick={beenden}>{letzter ? "Schließen" : "Tour beenden"}</button>
      <span class="spacer"></span>
      <button onclick={() => index--} disabled={index === 0}>Zurück</button>
      {#if letzter}
        <button class="primary" onclick={beenden}>Fertig</button>
      {:else}
        <!-- svelte-ignore a11y_autofocus -->
        <button class="primary" onclick={() => index++} autofocus>Weiter</button>
      {/if}
    </div>
  </div>
</div>

<style>
  .tour {
    position: fixed;
    inset: 0;
    z-index: 40;
  }
  .beispiel-dialog {
    position: fixed;
    inset: 0;
    z-index: 39;
  }
  .beispiel-seite {
    position: fixed;
    inset: 0;
    z-index: 39;
    overflow: auto;
    background: var(--bg);
  }
  /* Hervorgehobene Bereiche nicht unter dem Hinweis oben verstecken */
  .beispiel-seite :global([data-tour]) {
    scroll-margin-top: 40px;
  }
  .beispiel-hinweis {
    position: sticky;
    top: 0;
    z-index: 35;
    text-align: center;
    padding: 4px;
    font-size: 12px;
    font-weight: 600;
    background: var(--warn-soft);
    color: var(--warn);
  }
  .abdunkeln {
    position: absolute;
    inset: 0;
    background: rgba(10, 16, 24, 0.55);
  }
  /* Hervorhebung: alles ausser dem Ziel wird abgedunkelt */
  .spot {
    position: absolute;
    border-radius: 8px;
    box-shadow:
      0 0 0 3px var(--accent),
      0 0 0 9999px rgba(10, 16, 24, 0.55);
    transition: all 0.25s ease;
    pointer-events: none;
  }
  .karte {
    position: absolute;
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    padding: 14px 16px 12px;
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    transition: left 0.25s ease;
  }
  @media (prefers-reduced-motion: reduce) {
    .spot,
    .karte {
      transition: none;
    }
  }
  .schritt {
    font-size: 11px;
  }
  h3 {
    margin: 2px 0 6px;
    font-size: 16px;
  }
  p {
    margin: 0 0 10px;
    line-height: 1.45;
    font-size: 13px;
  }
  /* Gleich breite Knoepfe, damit „Weiter“ und „Fertig“ an derselben Stelle stehen */
  .knoepfe button:not(.ghost) {
    min-width: 76px;
  }
  .knoepfe {
    display: flex;
    gap: 6px;
    align-items: center;
  }
</style>
