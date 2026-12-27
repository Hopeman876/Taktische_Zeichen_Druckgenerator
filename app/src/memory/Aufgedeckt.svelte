<script lang="ts">
  // Die beiden zuletzt aufgedeckten Karten gross, dazu was gerade passiert. Die Hoehe ist fest
  // (bei langen Texten wird die Schrift kleiner), damit das Feld darunter beim Spielen nicht springt.
  import { endeText, gezeigtesPaar, parteiFarbe, parteiName, type Motive, type RundeZeile, type Seite, trennbar } from "../lib/memory";
  import Kartenbild from "./Kartenbild.svelte";

  let {
    runde,
    motive,
    ichPartei = null,
  }: {
    runde: RundeZeile;
    motive: Motive;
    /** Eigene Partei (Mitspieler), sonst `null`. */
    ichPartei?: number | null;
  } = $props();

  /** Ohne offene Karte bleibt das gerade gefundene Paar stehen, solange dieselbe Partei weiterspielt. */
  const paar = $derived(gezeigtesPaar(runde));
  const plaetze = $derived.by((): { zeichen: number; seite: Seite }[] => {
    if (paar) return [{ zeichen: paar.zeichen, seite: "zeichen" }, { zeichen: paar.zeichen, seite: "gegenstueck" }];
    return runde.offen.flatMap((i) => {
      const { zeichen, seite } = runde.karten[i];
      return zeichen === null || seite === null ? [] : [{ zeichen, seite }];
    });
  });
  const ichDran = $derived(ichPartei !== null && runde.am_zug === ichPartei);
  const wer = $derived(ichDran ? (runde.teams ? "Ihr" : "Du") : parteiName(runde, runde.am_zug));
  const farbe = $derived(runde.am_zug === null ? null : parteiFarbe(runde, runde.am_zug));

  /** Schrift des Textes: in Schritten kleiner, bis alles in den Kasten passt. */
  const SKALA_MIN = 0.4;
  const SKALA_SCHRITT = 0.05;
  let kasten: HTMLElement | undefined = $state();
  let inhalt: HTMLElement | undefined = $state();
  let breite = $state(0);

  function einpassen(): void {
    if (!kasten || !inhalt) return;
    inhalt.style.overflowWrap = "";
    for (let skala = 1; skala >= SKALA_MIN; skala -= SKALA_SCHRITT) {
      kasten.style.setProperty("--skala", String(skala));
      if (inhalt.offsetHeight <= kasten.clientHeight && inhalt.scrollWidth <= kasten.clientWidth) return;
    }
    // Selbst kleinste Schrift reicht nicht (sehr langes Wort ohne Trennstelle): im Wort umbrechen
    inhalt.style.overflowWrap = "anywhere";
  }
  $effect(() => {
    // Neu messen, sobald sich Text oder Breite aendern
    void [runde, motive, wer, breite];
    einpassen();
  });
  // Mit der nachgeladenen Schrift aendern sich die Masse
  void document.fonts.ready.then(einpassen);
</script>

<div class="aufgedeckt" style:--farbe={farbe} class:dran={ichDran && !runde.wartet}>
  <div class="karten">
    {#each [0, 1] as i (i)}
      <div class="platz" class:voll={plaetze[i]} class:paar style:--besitzer={paar ? parteiFarbe(runde, paar.partei) : null}>
        {#if plaetze[i]}<Kartenbild motiv={motive[plaetze[i].zeichen]} seite={plaetze[i].seite} />{/if}
      </div>
    {/each}
  </div>
  <div class="text" aria-live="polite" bind:this={kasten} bind:clientWidth={breite}>
    <div class="inhalt" bind:this={inhalt}>
      {#if !runde.laeuft}
        <strong class="ende">{endeText(runde)}</strong>
      {:else if runde.wartet}
        <strong class="daneben-text">Kein Paar</strong>
        <span>Merkt euch die Karten, gleich ist der Nächste dran.</span>
      {:else}
        <strong class="wer">{wer} {ichDran && !runde.teams ? "bist" : ichDran ? "seid" : "ist"} dran</strong>
        {#if paar}
          <span>Paar gefunden: <b>{trennbar(motive[paar.zeichen]?.name ?? "")}</b></span>
        {:else}
          <span>{runde.offen.length === 1 ? "Jetzt die passende Karte finden" : "Zwei Karten aufdecken"}</span>
        {/if}
      {/if}
      {#if !runde.laeuft && paar}<span>Letztes Paar: <b>{trennbar(motive[paar.zeichen]?.name ?? "")}</b></span>{/if}
    </div>
  </div>
</div>

<style>
  .aufgedeckt {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 12px;
    align-items: center;
    background: var(--panel);
    border: 2px solid var(--border);
    border-left: 8px solid var(--farbe, var(--border));
    border-radius: 10px;
    padding: 10px;
  }
  .dran {
    border-color: var(--farbe);
    background: color-mix(in srgb, var(--farbe) 10%, var(--panel));
  }
  .karten {
    display: flex;
    gap: 8px;
  }
  .platz {
    container-type: inline-size;
    position: relative;
    width: var(--karte, clamp(84px, 25vw, 150px));
    aspect-ratio: 1;
    border: 2px dashed var(--border);
    border-radius: 10px;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  /* Wie auf dem Feld: gelb = gerade aufgedeckt, Farbe der Partei = gefunden */
  .voll {
    background: #fff;
    border: 5px solid var(--aktuell);
    box-shadow: 0 0 0 2px var(--aktuell-kante);
  }
  .voll.paar {
    border-color: var(--besitzer);
    box-shadow: none;
  }
  /* So hoch wie die Karten daneben, egal wie viel Text dasteht */
  .text {
    height: var(--karte, clamp(84px, 25vw, 150px));
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-width: 0;
    overflow: hidden;
    font-size: calc(var(--schrift, 15px) * var(--skala, 1));
    line-height: 1.25;
  }
  .inhalt {
    display: flex;
    flex-direction: column;
    gap: 0.25em;
  }
  .text strong {
    font-size: 1.25em;
    line-height: 1.15;
  }
  /* Farben der Parteien sind im dunklen Design auf dem Grund schlecht lesbar: etwas aufhellen */
  .wer {
    color: color-mix(in srgb, var(--farbe) 80%, var(--text));
  }
  .daneben-text {
    color: var(--danger);
  }
  .ende {
    color: var(--ok);
  }
</style>
