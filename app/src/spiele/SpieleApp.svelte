<script lang="ts">
  // Spiele-Server: Anmeldung der Spielleitung, danach die Startseite und der Spiele-Dialog als ganze Seite
  // (Memory, Schiffe versenken, Bingo als PDF; Online-Bingo, Online-Schiffe-versenken und Online-Memory), dazu die Einstellungen der Spiele.
  import logo from "../../src-tauri/icons/Logo.png";
  import Anmeldung from "../components/Anmeldung.svelte";
  import BingoSitzungen from "../components/BingoSitzungen.svelte";
  import HilfeMenu from "../components/HilfeMenu.svelte";
  import Rueckfrage from "../components/Rueckfrage.svelte";
  import SpielDialog from "../components/SpielDialog.svelte";
  import Tour from "../components/Tour.svelte";
  import UeberDialog from "../components/UeberDialog.svelte";
  import { aufAbmeldung, fehlerText, zugang } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import { spiel } from "../lib/spiel.svelte";
  import type { TourBereich, TourDialog } from "../lib/tour";
  import type { Spielart } from "../lib/types";
  import { touren } from "../lib/touren.svelte";
  import SpielEinstellungen from "./SpielEinstellungen.svelte";
  import SpieleStartseite from "./SpieleStartseite.svelte";

  const STANDARD_NAME = "Taktische Zeichen Spiele";

  let angemeldet = $state(false);
  let geladen = $state(false);
  let appName = $state(STANDARD_NAME);
  let einstellungenOffen = $state(false);
  let ueberOffen = $state(false);

  /** Drucken oder Online-Start laeuft: solange nicht zur Startseite wechseln. */
  let beschaeftigt = $state(false);
  /** Uebersicht der Spielsitzungen, von der Startseite aus geoeffnet. */
  let sitzungenOffen = $state(false);
  /** Online-Spiel, fuer das die Spieleseite von der Startseite aus geoeffnet wurde. */
  let onlineArt = $state<Spielart | null>(null);

  function spielOeffnen(art: Spielart, online: boolean): void {
    spiel.artSetzen(art);
    onlineArt = online ? art : null;
    store.startseite = false;
  }

  function zurStartseite(): void {
    onlineArt = null;
    store.startseite = true;
  }

  const ONLINE_BEREICHE: Record<Spielart, TourBereich> = {
    bingo: "online-bingo",
    quiz: "online-schiffe",
    memory: "online-memory",
  };

  /** Bereich, in dem man gerade ist; `null` = keiner mit Tour (oder noch nicht bereit). */
  const bereich = $derived.by((): TourBereich | null => {
    if (!angemeldet || !geladen || store.rueckfrage || sitzungenOffen || ueberOffen) return null;
    if (einstellungenOffen) return "einstellungen";
    if (store.startseite) return "startseite";
    if (onlineArt) return ONLINE_BEREICHE[onlineArt];
    return "spiele";
  });
  $effect(() => {
    if (bereich && !touren.aktiv && !touren.gesehen(bereich)) touren.starten(bereich);
  });

  /** Spiele-Dialog fuer ein Online-Spiel (eine laufende Tour bestimmt es selbst). */
  const spielOnline = $derived(
    touren.aktiv ? Object.values(ONLINE_BEREICHE).includes(touren.aktiv) : onlineArt !== null,
  );

  /** Waren die Einstellungen vor der Tour offen? `null` = keine Tour laeuft. */
  let offenVorTour: boolean | null = null;

  function tourDialog(d: TourDialog | null): void {
    offenVorTour ??= einstellungenOffen;
    einstellungenOffen = d === "spiele-einstellungen" || offenVorTour;
  }

  function tourEnde(): void {
    einstellungenOffen = offenVorTour ?? false;
    offenVorTour = null;
    touren.beenden();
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
    geladen = true;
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
  {#if store.startseite}
    <SpieleStartseite
      {appName}
      drucken={(art) => spielOeffnen(art, false)}
      online={(art) => spielOeffnen(art, true)}
      sitzungen={() => (sitzungenOffen = true)}
      einstellungen={() => (einstellungenOffen = true)}
      ueberZeigen={() => (ueberOffen = true)}
      {abmelden}
    />
  {:else}
    <div class="app">
      <header class="leiste">
        <button
          class="zur-startseite"
          onclick={zurStartseite}
          disabled={beschaeftigt}
          title="Zurück zur Startseite"
          data-tour="zur-startseite"
        >
          <img src={logo} alt="" />Startseite
        </button>
        <strong class="titel">{appName}</strong>
        <span class="muted version">v{store.info?.version}</span>
        <span class="spacer"></span>
        <button onclick={() => store.katalogNeuLaden()} title="Vorlagen neu einlesen">Neu laden</button>
        <button onclick={() => (einstellungenOffen = true)} data-tour="spiele-einstellungen">Einstellungen</button>
        <button onclick={abmelden} title="Sitzung beenden">Abmelden</button>
        <HilfeMenu ueberZeigen={() => (ueberOffen = true)} />
      </header>
      <div class="haupt"><SpielDialog alsSeite online={spielOnline} bind:beschaeftigt /></div>
    </div>
  {/if}
  {#if store.meldung}
    <div class="meldung hinweis" class:fehler={store.meldung.art === "fehler"}>
      {store.meldung.text}
      <button class="ghost icon" onclick={() => (store.meldung = null)} aria-label="Meldung schließen">✕</button>
    </div>
  {/if}
  {#if sitzungenOffen}
    <BingoSitzungen schliessen={() => (sitzungenOffen = false)} />
  {/if}
  {#if einstellungenOffen}
    <SpielEinstellungen schliessen={() => (einstellungenOffen = false)} />
  {/if}
  {#if ueberOffen}
    <UeberDialog schliessen={() => (ueberOffen = false)} />
  {/if}
  {#if touren.aktiv}
    <Tour schritte={touren.schritte} ende={tourEnde} dialogSetzen={tourDialog} />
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
  .zur-startseite {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 11px 2px 6px;
  }
  .zur-startseite img {
    height: 26px;
    width: auto;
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
  /* Telefon: Name und Version stehen nur auf der Startseite */
  @media (max-width: 760px) {
    .leiste .titel,
    .leiste .version {
      display: none;
    }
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
