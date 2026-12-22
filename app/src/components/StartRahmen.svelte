<script lang="ts" module>
  /** Eine Kachel der Startseite. */
  export interface StartKarte {
    titel: string;
    text: string;
    bild: string;
    /** Eigenes Bild fuer das dunkle Design, wenn Linien oder Beschriftung sonst verschwinden. */
    bildDunkel?: string;
    aktion: () => void;
  }

  export interface StartAbschnitt {
    titel: string;
    /** Kleinere Kacheln (mehr nebeneinander). */
    klein?: boolean;
    karten: StartKarte[];
  }
</script>

<script lang="ts">
  // Gestaltung der Startseiten von Druckgenerator und Spiele-Server: Logo, Name, Knoepfe und Kacheln.
  import type { Snippet } from "svelte";
  import logo from "../../src-tauri/icons/Logo.png";
  import { store } from "../lib/store.svelte";

  let {
    appName,
    abschnitte,
    knoepfe,
  }: {
    appName: string;
    abschnitte: StartAbschnitt[];
    /** Allgemeine Knoepfe oben rechts (Einstellungen, Abmelden, ?-Menue …). */
    knoepfe: Snippet;
  } = $props();

  /** Mehr Kacheln passen nicht sinnvoll in eine Reihe; darueber geht es mit `SPALTEN_MEHRREIHIG` weiter. */
  const SPALTEN_MAX = 4;
  const SPALTEN_MEHRREIHIG = 3;

  /** Spalten eines Abschnitts: moeglichst alle Kacheln in einer Reihe, keine wird allein breitgezogen. */
  function spalten(anzahl: number): number {
    return anzahl <= SPALTEN_MAX ? anzahl : SPALTEN_MEHRREIHIG;
  }
</script>

<div class="start">
  <div class="inhalt">
    <header>
      <img class="logo" src={logo} alt="Logo {appName}" />
      <div class="titel">
        <h1>{appName}</h1>
        <p class="muted">Was möchtest du machen?</p>
      </div>
      <nav aria-label="Allgemein">{@render knoepfe()}</nav>
    </header>

    {#if store.katalogFehler}
      <div class="hinweis fehler">{store.katalogFehler}</div>
    {:else if store.katalogHinweis}
      <div class="hinweis">{store.katalogHinweis}</div>
    {/if}

    <main data-tour="startseite">
      {#each abschnitte as a, i (a.titel)}
        <section aria-labelledby="start-abschnitt-{i}">
          <h2 id="start-abschnitt-{i}">{a.titel}</h2>
          <div class="karten" class:vier={a.karten.length === 4} style:--spalten={spalten(a.karten.length)}>
            {#each a.karten as k (k.titel)}
              <button class="karte" class:klein={a.klein} onclick={k.aktion}>
                <picture class="bild">
                  {#if k.bildDunkel}<source srcset={k.bildDunkel} media="(prefers-color-scheme: dark)" />{/if}
                  <img src={k.bild} alt="" />
                </picture>
                <span class="text">
                  <span class="name">{k.titel}</span>
                  <span class="muted">{k.text}</span>
                </span>
              </button>
            {/each}
          </div>
        </section>
      {/each}
    </main>
    <span class="muted version">Version {store.info?.version}</span>
  </div>
</div>

<style>
  .start {
    --bild-flaeche: var(--accent-soft);
    height: 100%;
    overflow: auto;
  }
  .inhalt {
    /* Begrenzt, damit die Mauswege auf grossen Monitoren kurz bleiben */
    max-width: 1600px;
    margin: 0 auto;
    padding: 24px 32px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 24px;
  }
  .logo {
    width: 148px;
    height: auto;
    flex: none;
  }
  .titel {
    flex: 1;
    min-width: 0;
  }
  h1 {
    margin: 0;
    font-size: 30px;
    line-height: 1.15;
    letter-spacing: -0.01em;
    overflow-wrap: break-word;
  }
  .titel p {
    margin: 6px 0 0;
    font-size: 19px;
  }
  nav {
    align-self: flex-start;
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
  }
  main {
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    font-size: 18px;
    text-transform: none;
    letter-spacing: 0;
    color: var(--text);
  }
  .karten {
    display: grid;
    grid-template-columns: repeat(var(--spalten), minmax(0, 1fr));
    gap: 16px;
  }
  /* Vier Kacheln brauchen Platz, sonst zwei Reihen zu je zwei */
  @media (max-width: 1040px) {
    .karten.vier {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  .karte {
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 0;
    overflow: hidden;
    border-radius: 10px;
    text-align: left;
    white-space: normal;
  }
  /* Bildhoehe folgt in Grenzen der Fensterhoehe, damit moeglichst alles auf eine Seite passt */
  .bild {
    height: clamp(170px, 23vh, 230px);
    padding: 12px;
    display: flex;
    justify-content: center;
    background: var(--bild-flaeche);
  }
  .klein .bild {
    height: clamp(140px, 18vh, 180px);
  }
  .bild img {
    max-width: 100%;
    height: 100%;
    object-fit: contain;
  }
  /* Dunkles Design: dunkle Flaeche, weisse Karten und Boegen etwas gedaempft */
  @media (prefers-color-scheme: dark) {
    .start {
      --bild-flaeche: var(--panel-2);
    }
    .bild img {
      filter: brightness(0.88);
    }
  }
  .text {
    padding: 14px 16px 16px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 14px;
    line-height: 1.45;
  }
  .name {
    font-size: 18px;
    font-weight: 700;
    line-height: 1.25;
    color: var(--accent);
  }
  .version {
    font-size: 12px;
  }

  /* Telefon: Karten als Liste mit kleinem Bild links (Grenze wie SCHMAL_MEDIA in App.svelte) */
  @media (max-width: 760px) {
    .inhalt {
      padding: 14px 12px 20px;
      gap: 16px;
    }
    header {
      flex-wrap: wrap;
      gap: 12px 14px;
    }
    .logo {
      width: 100px;
    }
    h1 {
      font-size: 20px;
    }
    .titel p {
      font-size: 15px;
    }
    nav {
      flex-basis: 100%;
      justify-content: flex-start;
    }
    nav :global(button) {
      min-height: 40px;
    }
    .karten,
    .karten.vier {
      grid-template-columns: minmax(0, 1fr);
      gap: 8px;
    }
    .karte {
      flex-direction: row;
      align-items: center;
      gap: 12px;
      padding: 8px;
    }
    .bild,
    .klein .bild {
      flex: none;
      width: 112px;
      height: 74px;
      padding: 5px;
      border-radius: 6px;
    }
    .text {
      min-width: 0;
      padding: 0;
      gap: 2px;
      font-size: 13px;
    }
    .name {
      font-size: 16px;
    }
  }
</style>
