<script lang="ts">
  // Spiele-Server: Anmeldung der Spielleitung, danach der Spiele-Dialog als ganze Seite
  // (Memory, Quiz, Bingo als PDF und Online-Bingo), dazu die Einstellungen der Spiele.
  import Anmeldung from "../components/Anmeldung.svelte";
  import Rueckfrage from "../components/Rueckfrage.svelte";
  import SpielDialog from "../components/SpielDialog.svelte";
  import { aufAbmeldung, fehlerText, zugang } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import SpielEinstellungen from "./SpielEinstellungen.svelte";

  const STANDARD_NAME = "Taktische Zeichen Spiele";

  let angemeldet = $state(false);
  let geladen = $state(false);
  let appName = $state(STANDARD_NAME);
  let einstellungenOffen = $state(false);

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
      <button onclick={() => (einstellungenOffen = true)}>Einstellungen</button>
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
