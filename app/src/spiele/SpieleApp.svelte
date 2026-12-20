<script lang="ts">
  // Spiele-Server: Anmeldung der Spielleitung, danach der Spiele-Dialog als ganze Seite
  // (Memory, Schiffe versenken, Bingo als PDF; Online-Bingo und Online-Schiffe-versenken), dazu die Einstellungen der Spiele.
  import Anmeldung from "../components/Anmeldung.svelte";
  import Rueckfrage from "../components/Rueckfrage.svelte";
  import SpielDialog from "../components/SpielDialog.svelte";
  import Tour from "../components/Tour.svelte";
  import { aufAbmeldung, fehlerText, zugang } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import { SPIELE_TOUR_SCHRITTE, type TourDialog } from "../lib/tour";
  import SpielEinstellungen from "./SpielEinstellungen.svelte";

  const STANDARD_NAME = "Taktische Zeichen Spiele";

  let angemeldet = $state(false);
  let geladen = $state(false);
  let appName = $state(STANDARD_NAME);
  let einstellungenOffen = $state(false);
  let tour = $state<{ ersterStart: boolean } | null>(null);

  /** Merkt im Browser, dass die Tour gesehen wurde (die Einstellungen gelten fuer alle Nutzer). */
  const TOUR_GESEHEN = "tzdg-spiele-tour-gesehen";

  function tourGesehen(): boolean {
    try {
      return localStorage.getItem(TOUR_GESEHEN) === "1";
    } catch {
      return true;
    }
  }

  /** Die Tour oeffnet die Einstellungen fuer ihren Schritt (und schliesst sie danach wieder). */
  let einstellungenVonTour = false;

  function tourDialog(d: TourDialog | null): void {
    if (d === "spiele-einstellungen") {
      if (!einstellungenOffen) einstellungenVonTour = true;
      einstellungenOffen = true;
    } else if (einstellungenVonTour) {
      einstellungenOffen = false;
      einstellungenVonTour = false;
    }
  }

  function tourEnde(nichtMehrZeigen: boolean): void {
    tour = null;
    if (!nichtMehrZeigen) return;
    try {
      localStorage.setItem(TOUR_GESEHEN, "1");
    } catch {
      // gesperrter Speicher: Tour erscheint beim naechsten Mal wieder
    }
  }

  zugang
    .status()
    .then((s) => {
      appName = s.app_name;
      document.title = s.app_name;
      angemeldet = s.angemeldet;
      if (s.angemeldet) void starten();
    })
    .catch((e) => store.fehler(fehlerText(e)));
  aufAbmeldung(() => (angemeldet = false));

  async function starten(): Promise<void> {
    await store.start();
    // Die Einfuehrungstour gehoert zum Druckgenerator
    if (store.einstellungen) store.einstellungen.tour_gesehen = true;
    geladen = true;
    if (!tourGesehen()) tour = { ersterStart: true };
  }

  function nachAnmeldung(): void {
    if (geladen) location.reload();
    else {
      angemeldet = true;
      void starten();
    }
  }

  async function abmelden(): Promise<void> {
    await zugang.abmelden().catch(() => {});
    location.reload();
  }
</script>

{#if !angemeldet}
  <Anmeldung {appName} angemeldet={nachAnmeldung} />
{:else if !geladen}
  <div class="laden">
    {#if store.meldung?.art === "fehler"}
      <div class="hinweis fehler">{store.meldung.text}</div>
    {:else}
      <span class="muted">{store.ladeStatus}</span>
    {/if}
  </div>
{:else}
  <div class="app">
    <header class="leiste">
      <strong class="titel">{appName}</strong>
      <span class="muted version">v{store.info?.version}</span>
      <span class="spacer"></span>
      <button onclick={() => store.katalogNeuLaden()} title="Vorlagen neu einlesen">Neu laden</button>
      <button onclick={() => (tour = { ersterStart: false })} title="Einführungstour starten" data-tour="spiele-tour">
        Tour
      </button>
      <button onclick={() => (einstellungenOffen = true)} data-tour="spiele-einstellungen">Einstellungen</button>
      <button onclick={abmelden} title="Sitzung beenden">Abmelden</button>
    </header>
    {#if store.meldung}
      <div class="meldung hinweis" class:fehler={store.meldung.art === "fehler"}>
        {store.meldung.text}
        <button class="ghost icon" onclick={() => (store.meldung = null)} aria-label="Meldung schließen">✕</button>
      </div>
    {/if}
    <div class="haupt"><SpielDialog alsSeite /></div>
  </div>
  {#if einstellungenOffen}
    <SpielEinstellungen schliessen={() => (einstellungenOffen = false)} />
  {/if}
  {#if tour}
    <Tour schritte={SPIELE_TOUR_SCHRITTE} ersterStart={tour.ersterStart} ende={tourEnde} dialogSetzen={tourDialog} />
  {/if}
{/if}

<Rueckfrage />

<style>
  .laden {
    height: 100%;
    display: grid;
    place-items: center;
  }
  .app {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .leiste {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    flex-wrap: wrap;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  .titel {
    font-size: 15px;
  }
  .version {
    font-size: 12px;
  }
  .haupt {
    flex: 1;
    min-height: 0;
  }
  /* Telefon: die Seite waechst mit dem Inhalt und scrollt als Ganzes */
  @media (max-width: 760px) {
    .app {
      height: auto;
      min-height: 100%;
    }
    .haupt {
      flex: none;
    }
  }
  .meldung {
    position: fixed;
    left: 50%;
    bottom: 20px;
    transform: translateX(-50%);
    z-index: 20;
    max-width: min(720px, calc(100vw - 32px));
    display: flex;
    align-items: center;
    gap: 8px;
    box-shadow: var(--shadow);
    white-space: normal;
  }
</style>
