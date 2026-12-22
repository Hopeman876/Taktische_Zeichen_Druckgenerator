<script lang="ts">
  // Rahmen der Dialoge im Bereich „Sortierkoffer beschriften“: Titel, Inhalt, Knoepfe. Mit `voll`
  // fuellt er am Telefon den ganzen Bildschirm.
  import type { Snippet } from "svelte";
  import { store } from "../lib/store.svelte";

  let {
    titel,
    schliessen,
    voll = false,
    breite = 560,
    kopf,
    children,
    knoepfe,
  }: {
    titel: string;
    schliessen: () => void;
    voll?: boolean;
    /** Groesste Breite in px. */
    breite?: number;
    /** Weitere Elemente unter der Titelzeile, die beim Scrollen stehen bleiben. */
    kopf?: Snippet;
    children: Snippet;
    knoepfe: Snippet;
  } = $props();
  const id = $props.id();

  let dialog: HTMLDivElement | undefined = $state();
  $effect(() => {
    const vorher = document.activeElement;
    dialog?.focus();
    return () => vorher instanceof HTMLElement && vorher.focus({ preventScroll: true });
  });

  /** Tabulator bleibt im Dialog. */
  function taste(e: KeyboardEvent): void {
    if (store.rueckfrage) return;
    if (e.key === "Escape") {
      e.stopPropagation();
      schliessen();
    } else if (e.key === "Tab" && dialog) {
      const ziele = [...dialog.querySelectorAll<HTMLElement>("button, input, select, textarea")].filter(
        (x) => !x.matches(":disabled") && x.offsetParent !== null,
      );
      const [erstes, letztes] = [ziele[0], ziele[ziele.length - 1]];
      if (e.shiftKey && (document.activeElement === erstes || document.activeElement === dialog)) {
        e.preventDefault();
        letztes?.focus();
      } else if (!e.shiftKey && document.activeElement === letztes) {
        e.preventDefault();
        erstes?.focus();
      }
    }
  }
</script>

<div
  class="overlay"
  class:voll
  role="presentation"
  onclick={(e) => e.target === e.currentTarget && schliessen()}
  onkeydown={taste}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="ud-{id}"
    tabindex="-1"
    style:--breite="{breite}px"
    bind:this={dialog}
  >
    <header>
      <h3 id="ud-{id}">{titel}</h3>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>
    {#if kopf}<div class="kopf">{@render kopf()}</div>{/if}
    <div class="inhalt">{@render children()}</div>
    <footer>{@render knoepfe()}</footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(var(--breite), calc(100vw - 32px));
    max-height: calc(100dvh - 48px);
    display: flex;
    flex-direction: column;
    outline: 0;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
  }
  header {
    border-bottom: 1px solid var(--border);
    justify-content: space-between;
  }
  footer {
    border-top: 1px solid var(--border);
    justify-content: flex-end;
    flex-wrap: wrap;
  }
  h3 {
    margin: 0;
    font-size: 16px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .kopf {
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  .inhalt {
    padding: 12px 16px;
    overflow: hidden auto;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    align-content: start;
  }
  @media (max-width: 760px) {
    .voll {
      place-items: stretch;
    }
    .voll .dialog {
      width: 100vw;
      height: 100dvh;
      max-height: none;
      border-radius: 0;
    }
    .voll .inhalt {
      flex: 1;
    }
    header,
    footer,
    .kopf,
    .inhalt {
      padding-inline: 12px;
    }
  }
</style>
