<script lang="ts">
  // Vorderseite einer Karte: das Zeichen oder sein Gegenstueck (hinterlegtes Bild, sonst der Name).
  import { trennbar, type Motiv, type Seite } from "../lib/memory";

  let { motiv, seite }: { motiv: Motiv | undefined; seite: Seite | null } = $props();

  /** Schriftgroesse in Prozent der Kartenbreite: Grenzen und Abstimmung auf laengstes Wort und Textmenge. */
  const SCHRIFT_MIN = 7;
  const SCHRIFT_MAX = 16;
  const JE_WORT = 145;
  const JE_TEXT = 105;

  const text = $derived(trennbar(motiv?.name ?? ""));
  /** So gross wie moeglich, ohne dass Woerter ausserhalb der Trennstellen umbrechen. */
  const schrift = $derived.by(() => {
    const name = motiv?.name ?? "";
    const wort = Math.max(1, ...text.split(/[\s\u00AD-]+/).map((w) => w.length));
    return Math.max(SCHRIFT_MIN, Math.min(SCHRIFT_MAX, JE_WORT / wort, JE_TEXT / Math.sqrt(name.length || 1)));
  });
</script>

{#if motiv && seite === "zeichen"}
  <img class="zeichen" src={motiv.bild} alt="Zeichen" />
{:else if motiv?.paarbild}
  <img class="foto" src={motiv.paarbild} alt="Bild" />
{:else if motiv}
  <span class="name" lang="de" style:font-size="{schrift}cqw">{text}</span>
{/if}

<style>
  /* Bild absolut einpassen: hohe Grafiken duerfen die Karte nicht strecken */
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .zeichen {
    padding: 7%;
  }
  .foto {
    padding: 3%;
    border-radius: 8%;
  }
  .name {
    color: #1c2430;
    font-weight: 700;
    line-height: 1.15;
    text-align: center;
    padding: 4%;
    max-width: 100%;
    max-height: 100%;
    overflow: hidden;
    hyphens: auto;
    overflow-wrap: anywhere;
  }
</style>
