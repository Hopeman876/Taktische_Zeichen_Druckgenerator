<script lang="ts">
  // Die beiden zuletzt aufgedeckten Karten gross, dazu was gerade passiert. Die Hoehe bleibt gleich,
  // damit das Feld darunter beim Spielen nicht springt.
  import { endeText, parteiFarbe, parteiName, type Motive, type RundeZeile, type Seite, trennbar } from "../lib/memory";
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

  const letzter = $derived(runde.gefunden[runde.gefunden.length - 1]);
  /** Ohne offene Karte bleibt das gerade gefundene Paar stehen, solange dieselbe Partei weiterspielt. */
  const paar = $derived(
    letzter && runde.offen.length === 0 && (letzter.partei === runde.am_zug || !runde.laeuft) ? letzter : undefined,
  );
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
</script>

<div class="aufgedeckt" style:--farbe={farbe} class:dran={ichDran && !runde.wartet}>
  <div class="karten">
    {#each [0, 1] as i (i)}
      <div class="platz" class:voll={plaetze[i]} class:paar class:daneben={runde.wartet}>
        {#if plaetze[i]}<Kartenbild motiv={motive[plaetze[i].zeichen]} seite={plaetze[i].seite} />{/if}
      </div>
    {/each}
  </div>
  <div class="text" aria-live="polite">
    {#if !runde.laeuft}
      <strong class="ende">{endeText(runde)}</strong>
    {:else if runde.wartet}
      <strong class="daneben-text">Kein Paar</strong>
      <span>Merkt euch die Karten, gleich ist der Nächste dran.</span>
    {:else}
      <strong class="wer">{wer} {ichDran && !runde.teams ? "bist" : ichDran ? "seid" : "ist"} dran</strong>
      {#if paar}
        <span>Paar gefunden: <b>{trennbar(motive[paar.zeichen]?.name ?? "")}</b>. Gleich noch einmal!</span>
      {:else}
        <span>{runde.offen.length === 1 ? "Jetzt die passende Karte finden" : "Zwei Karten aufdecken"}</span>
      {/if}
    {/if}
    {#if !runde.laeuft && paar}<span>Letztes Paar: <b>{trennbar(motive[paar.zeichen]?.name ?? "")}</b></span>{/if}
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
  .voll {
    background: #fff;
    border: 3px solid #f0c060;
  }
  .voll.paar {
    border-color: var(--ok);
  }
  .voll.daneben {
    border-color: #b42318;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--schrift, 15px);
    overflow-wrap: anywhere;
  }
  .text strong {
    font-size: 1.25em;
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
