<script lang="ts">
  // ?-Menue: Touren der Bereiche, im Hauptmenue dazu Ueber, im Druckgenerator auch
  // Benutzerhandbuch (folgt) und Schriften pruefen.
  // In Dialogen (nur `bereiche`) startet ein Klick direkt, wenn es nur eine Tour gibt.
  import type { TourBereich } from "../lib/tour";
  import { touren } from "../lib/touren.svelte";

  let {
    bereiche,
    haupt,
    ueberZeigen,
  }: {
    /** Touren im Menue (Standard: alle). */
    bereiche?: TourBereich[];
    /** Weitere Eintraege des Hauptmenues (nur Druckgenerator). */
    haupt?: { schriftenPruefen: () => void };
    /** Oeffnet den „Über“-Dialog (nur im Hauptmenue). */
    ueberZeigen?: () => void;
  } = $props();

  const liste = $derived(touren.verfuegbar.filter((b) => !bereiche || bereiche.includes(b)));

  function klick(): void {
    if (!haupt && !ueberZeigen && liste.length === 1) touren.starten(liste[0]);
    else {
      nachRechts = (wurzel?.getBoundingClientRect().right ?? MENUE_PLATZ_PX) < MENUE_PLATZ_PX;
      offen = !offen;
    }
  }

  /** Breite des Menues samt Rand; steht der Knopf weiter links, klappt es nach rechts auf (Telefon). */
  const MENUE_PLATZ_PX = 240;

  let offen = $state(false);
  let nachRechts = $state(false);
  let wurzel: HTMLElement | undefined = $state();

  function waehle(aktion: () => void): void {
    offen = false;
    aktion();
  }

  function aussen(e: MouseEvent): void {
    if (offen && wurzel && !wurzel.contains(e.target as Node)) offen = false;
  }
</script>

<svelte:window onclick={aussen} onkeydown={(e) => e.key === "Escape" && (offen = false)} />

<div class="hilfe" bind:this={wurzel} data-tour={bereiche ? undefined : "hilfe"}>
  <button class="frage" onclick={klick} aria-expanded={offen} title={bereiche ? "Tour zu diesem Bereich" : "Hilfe"}>?</button>
  {#if offen}
    <div class="menue" class:nach-rechts={nachRechts} role="menu">
      {#if haupt}
        <button role="menuitem" disabled title="Das Benutzerhandbuch folgt in einer späteren Version">
          Benutzerhandbuch <span class="muted">(folgt)</span>
        </button>
        <div class="trenn"></div>
      {/if}
      <div class="gruppe muted" role="presentation">Touren</div>
      {#each liste as b (b)}
        <button role="menuitem" onclick={() => waehle(() => touren.starten(b))}>{touren.name(b)}</button>
      {/each}
      {#if haupt}
        <div class="trenn"></div>
        <button role="menuitem" onclick={() => waehle(haupt.schriftenPruefen)}>Schriften prüfen …</button>
      {/if}
      {#if ueberZeigen}
        {#if !haupt}<div class="trenn"></div>{/if}
        <button role="menuitem" onclick={() => waehle(ueberZeigen)}>Über …</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .hilfe {
    position: relative;
  }
  .frage {
    font-weight: 700;
    width: 32px;
    padding: 5px 0;
  }
  .menue {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    z-index: 15;
    min-width: 220px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    padding: 4px;
    display: flex;
    flex-direction: column;
  }
  .menue.nach-rechts {
    right: auto;
    left: 0;
  }
  .menue button {
    border: none;
    text-align: left;
    padding: 7px 10px;
    background: transparent;
  }
  .menue button:hover:not(:disabled) {
    background: var(--accent-soft);
  }
  .gruppe {
    font-size: 12px;
    padding: 4px 10px 2px;
  }
  .trenn {
    border-top: 1px solid var(--border);
    margin: 4px 0;
  }
</style>
