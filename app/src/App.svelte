<script lang="ts">
  import { untrack } from "svelte";
  import logo from "../src-tauri/icons/Logo.png";
  import Anmeldung from "./components/Anmeldung.svelte";
  import AuftragListe from "./components/AuftragListe.svelte";
  import EinstellungenDialog from "./components/EinstellungenDialog.svelte";
  import ExportDialog from "./components/ExportDialog.svelte";
  import SpeichernDialog from "./components/SpeichernDialog.svelte";
  import ProjektWahl from "./components/ProjektWahl.svelte";
  import MassblattAnsicht from "./components/MassblattAnsicht.svelte";
  import HilfeMenu from "./components/HilfeMenu.svelte";
  import KategorieBaum from "./components/KategorieBaum.svelte";
  import Rueckfrage from "./components/Rueckfrage.svelte";
  import SchriftenDialog from "./components/SchriftenDialog.svelte";
  import SpielDialog from "./components/SpielDialog.svelte";
  import Splash from "./components/Splash.svelte";
  import Startseite from "./components/Startseite.svelte";
  import Tour from "./components/Tour.svelte";
  import UeberDialog from "./components/UeberDialog.svelte";
  import UebersichtSeite from "./components/UebersichtSeite.svelte";
  import UebersichtWahl from "./components/UebersichtWahl.svelte";
  import Trenner from "./components/Trenner.svelte";
  import VorlagenGrid from "./components/VorlagenGrid.svelte";
  import Vorschau from "./components/Vorschau.svelte";
  import { api, aufAbmeldung, fehlerText, istWeb, zugang } from "./lib/api";
  import { jsonDateiOeffnen, jsonSpeichernUnter, ordnerWaehlen as ordnerDialog, PROJEKT_FILTER, PROJEKT_ODER_SET_FILTER } from "./lib/plattform";
  import { spiel } from "./lib/spiel.svelte";
  import { alsSpielZeichen, fehlendeListe, istSetDatei, vorlagenAufloesen, zeichenAusDatei, type GeleseneDatei } from "./lib/setdatei";
  import { vorlageAusPfad } from "./lib/spiel.svelte";
  import { store } from "./lib/store.svelte";
  import type { AppBereich, TourBereich, TourDialog } from "./lib/tour";
  import { touren } from "./lib/touren.svelte";
  import type { Layout, Session, Spielart } from "./lib/types";
  import { uebersicht } from "./lib/uebersicht.svelte";

  type Dialog =
    | "einstellungen"
    | "export"
    | "spiel"
    | "ueber"
    | "schriften"
    | "massblatt"
    | "projekt-oeffnen"
    | "projekt-speichern"
    | "uebersicht-wahl";
  let dialog = $state<Dialog | null>(null);

  // ---------------------------------------------------------------------------------------------
  // Schmale Bildschirme (Telefon): statt der Spalten ein Bereich mit Reitern.
  // Grenze passend zu den @media-Regeln in den Komponenten (max-width: 760px).
  // ---------------------------------------------------------------------------------------------
  const SCHMAL_MEDIA = "(max-width: 760px)";
  const BEREICHE: { id: AppBereich; label: string }[] = [
    { id: "kategorien", label: "Ordner" },
    { id: "vorlagen", label: "Vorlagen" },
    { id: "auftrag", label: "Projekt" },
    { id: "vorschau", label: "Vorschau" },
  ];
  const schmalAbfrage = window.matchMedia(SCHMAL_MEDIA);
  let schmal = $state(schmalAbfrage.matches);
  schmalAbfrage.addEventListener("change", (e) => (schmal = e.matches));
  // Auswahl im Katalog oder Auftrag zeigt am Telefon direkt die Vorschau
  // (nicht waehrend einer Tour: sie setzt Beispiele ein und waehlt die Reiter selbst)
  let letzteAnsicht: unknown = null;
  $effect(() => {
    const a = store.ansicht;
    if (schmal && !touren.aktiv && a && a !== letzteAnsicht) store.bereich = "vorschau";
    letzteAnsicht = a;
  });
  // Ordnerwahl am Telefon fuehrt zu den Vorlagen
  let letzterPfad = store.kategoriePfad;
  $effect(() => {
    const p = store.kategoriePfad;
    if (schmal && !touren.aktiv && p !== letzterPfad) store.bereich = "vorlagen";
    letzterPfad = p;
  });

  // ---------------------------------------------------------------------------------------------
  // Splash-Screen: bleibt sichtbar, bis alles geladen ist - mindestens SPLASH_MIN_MS.
  // Die Mindestdauer kann hier angepasst werden (Millisekunden).
  // ---------------------------------------------------------------------------------------------
  const SPLASH_MIN_MS = 2500;
  let splash = $state(true);

  // Im Browser zuerst anmelden (gemeinsamer Zugangscode); die Desktop-App startet sofort.
  const STANDARD_APP_NAME = "Taktische Zeichen Druckgenerator";
  let angemeldet = $state(!istWeb);
  let appName = $state(STANDARD_APP_NAME);
  if (istWeb) {
    zugang
      .status()
      .then((s) => {
        appName = s.app_name;
        document.title = s.app_name;
        angemeldet = s.angemeldet;
        if (s.angemeldet) void starten();
      })
      .catch((e) => store.fehler(fehlerText(e)));
    // Sitzung abgelaufen oder abgemeldet: neu anmelden, danach frisch laden
    aufAbmeldung(() => (angemeldet = false));
  } else {
    void starten();
  }

  function nachAnmeldung(): void {
    if (store.einstellungen) location.reload();
    else {
      angemeldet = true;
      void starten();
    }
  }

  async function abmelden(): Promise<void> {
    await zugang.abmelden().catch(() => {});
    location.reload();
  }

  async function starten(): Promise<void> {
    const beginn = performance.now();
    await store.start();
    const rest = SPLASH_MIN_MS - (performance.now() - beginn);
    if (rest > 0) await new Promise((r) => setTimeout(r, rest));
    splash = false;
  }

  // ---------------------------------------------------------------------------------------------
  // Touren: je Bereich eine, sie startet beim ersten Betreten (siehe lib/touren.svelte.ts)
  // ---------------------------------------------------------------------------------------------

  /** Online-Spiel, fuer das der Spiele-Dialog ueber „Online spielen“ geoeffnet wurde. */
  let onlineArt = $state<Spielart | null>(null);

  const ONLINE_BEREICHE: Record<Spielart, TourBereich> = {
    bingo: "online-bingo",
    quiz: "online-schiffe",
    memory: "online-memory",
  };

  /** Bereich, in dem man gerade ist; `null` = keiner mit Tour (oder noch nicht bereit). */
  const bereich = $derived.by((): TourBereich | null => {
    if (!angemeldet || splash || !store.einstellungen || store.rueckfrage) return null;
    if (dialog === "einstellungen" || dialog === "export") return dialog;
    if (dialog === "spiel") {
      if (onlineArt) return ONLINE_BEREICHE[onlineArt];
      return "spiele";
    }
    if (dialog) return null;
    if (uebersicht.offen) return "uebersicht";
    return store.startseite ? "startseite" : "projekt";
  });
  $effect(() => {
    if (bereich && !touren.aktiv && !touren.gesehen(bereich)) touren.starten(bereich);
  });

  /** Spiele-Dialog fuer ein Online-Spiel (eine laufende Tour bestimmt es selbst). */
  const spielOnline = $derived(
    touren.aktiv ? Object.values(ONLINE_BEREICHE).includes(touren.aktiv) : onlineArt !== null,
  );

  /** Eine laufende Tour bestimmt, ob der Bereich „Sortierkoffer beschriften“ zu sehen ist. */
  const uebersichtZeigen = $derived(touren.aktiv ? touren.aktiv === "uebersicht" : uebersicht.offen);
  $effect(() => {
    if (touren.aktiv === "uebersicht") return untrack(() => uebersicht.beispielZeigen(store.katalog));
  });

  /** Dialog, der vor der Tour offen war; `undefined` = keine Tour laeuft. */
  let dialogVorTour: typeof dialog | undefined = undefined;

  function tourDialog(d: TourDialog | null): void {
    if (dialogVorTour === undefined) dialogVorTour = dialog;
    dialog = d ?? dialogVorTour;
  }

  function tourEnde(): void {
    dialog = dialogVorTour ?? null;
    dialogVorTour = undefined;
    touren.beenden();
  }

  // Ziehbare Bereichsgroessen (gespeichert in settings.json -> oberflaeche)
  const GRENZEN = {
    kategorienMin: 160,
    vorschauMin: 300,
    mitteMin: 380,
    trenner: 8,
    anteilMin: 0.15,
    anteilMax: 0.85,
  };
  let hauptEl: HTMLElement | undefined = $state();
  let mitteEl: HTMLElement | undefined = $state();

  const ob = $derived(store.einstellungen?.oberflaeche ?? store.info?.standard_oberflaeche ?? null);

  function begrenze(v: number, min: number, max: number): number {
    return Math.min(Math.max(v, min), Math.max(min, max));
  }

  /** Platz, der fuer Kategorien + Vorschau maximal zur Verfuegung steht. */
  function seitenPlatz(): number {
    const breite = hauptEl?.clientWidth ?? 1400;
    return breite - GRENZEN.mitteMin - 2 * GRENZEN.trenner;
  }

  function kategorienZiehen(d: number): void {
    if (!ob) return;
    ob.kategorien_px = begrenze(ob.kategorien_px + d, GRENZEN.kategorienMin, seitenPlatz() - ob.vorschau_px);
  }

  function vorschauZiehen(d: number): void {
    if (!ob) return;
    ob.vorschau_px = begrenze(ob.vorschau_px - d, GRENZEN.vorschauMin, seitenPlatz() - ob.kategorien_px);
  }

  function anteilZiehen(d: number): void {
    if (!ob) return;
    const hoehe = mitteEl?.clientHeight ?? 800;
    ob.vorlagen_anteil = begrenze(ob.vorlagen_anteil + d / hoehe, GRENZEN.anteilMin, GRENZEN.anteilMax);
  }

  function standard(): NonNullable<typeof ob> | null {
    return store.info?.standard_oberflaeche ?? null;
  }


  // Auftrag nach jeder Aenderung (Posten oder Druckeinstellungen) verzoegert pruefen
  const PRUEF_VERZOEGERUNG_MS = 300;
  $effect(() => {
    if (!store.einstellungen) return;
    // Snapshots lesen -> jede Aenderung an Posten/Konfiguration loest die Pruefung aus
    $state.snapshot(store.posten);
    $state.snapshot(store.config);
    const t = setTimeout(() => store.pruefen(), PRUEF_VERZOEGERUNG_MS);
    return () => clearTimeout(t);
  });

  async function ordnerWaehlen(): Promise<void> {
    const o = await ordnerDialog("Vorlagenordner wählen", store.vorlagenOrdner);
    if (o && store.einstellungen) {
      store.einstellungen.vorlagen_ordner = o;
      store.kategoriePfad = "";
      store.speichern();
      await store.katalogNeuLaden();
    }
  }

  /** F5: Vorlagen neu einlesen, beim Beschriften der Sortierkoffer auch fehlende Grafiken neu suchen. */
  function neuEinlesen(): void {
    void store.katalogNeuLaden();
    if (uebersicht.offen) void uebersicht.pruefen();
  }

  function layoutSetzen(l: Layout): void {
    if (!store.einstellungen) return;
    store.einstellungen.config.layout = l;
    store.speichern();
    void store.schriftAnpassen();
  }

  async function exportOeffnen(): Promise<void> {
    if (await store.darfWechseln()) dialog = "export";
  }

  async function projektSpeichern(): Promise<void> {
    if (!(await store.darfWechseln())) return;
    if (istWeb) {
      dialog = "projekt-speichern";
      return;
    }
    try {
      const pfad = await jsonSpeichernUnter(store.session(), "Projekt.tzdg.json", PROJEKT_FILTER);
      if (pfad) store.hinweis(`Projekt gespeichert: ${pfad}`);
    } catch (e) {
      store.fehler(fehlerText(e));
    }
  }

  /** Oeffnet ein Projekt oder ein Zeichen-Set: aus einer Datei, in der Web-App auch aus der Liste des Servers. */
  async function projektLaden(): Promise<void> {
    if (!(await store.darfWechseln())) return;
    if (istWeb) {
      dialog = "projekt-oeffnen";
      return;
    }
    try {
      const d = await jsonDateiOeffnen(PROJEKT_ODER_SET_FILTER);
      if (!d) return;
      if (istSetDatei(d.daten)) await setUebernehmen(zeichenAusDatei(d));
      else await projektUebernehmen(d.daten as Session, "");
    } catch (e) {
      store.fehler(`Datei nicht lesbar: ${fehlerText(e)}`);
    }
  }

  async function projektUebernehmen(s: Session, name: string): Promise<void> {
    try {
      if (s?.format !== "tzdg-session") throw new Error("Das ist weder ein Projekt noch ein Zeichen-Set.");
      if (
        store.posten.length > 0 &&
        !(await store.bestaetigen("Projekt öffnen", "Das aktuelle Projekt wird ersetzt.", "Weiter"))
      )
        return;
      const mitConfig = await store.bestaetigen(
        "Druckeinstellungen",
        "Auch die Druckeinstellungen (Größen, Schrift, …) aus dem Projekt übernehmen?",
        "Übernehmen",
      );
      const { alle, fehlend } = await vorlagenAufloesen(s.posten);
      store.sessionUebernehmen({ ...s, posten: alle }, mitConfig);
      store.projektName = name;
      store.startseite = false;
      store.hinweis(`Projekt geladen: ${s.posten.length} Positionen`);
      if (fehlend.length > 0)
        await store.melden(
          `${fehlend.length} ${fehlend.length === 1 ? "Vorlage fehlt" : "Vorlagen fehlen"}`,
          `Sie liegen nicht im Vorlagenordner und sind im Projekt rot markiert:\n${fehlendeListe(fehlend)}`,
        );
    } catch (e) {
      store.fehler(`Projekt nicht lesbar: ${fehlerText(e)}`);
    }
  }

  /** Zeichen eines Sets als Grundlage: neues Projekt oder Ergaenzung des offenen. */
  async function setUebernehmen(set: GeleseneDatei): Promise<void> {
    try {
      const { gefunden, fehlend } = await vorlagenAufloesen(set.zeichen);
      const vorlagen = alsSpielZeichen(gefunden).map((z) => vorlageAusPfad(z.vorlage));
      let ergaenzen = false;
      if (vorlagen.length > 0) {
        if (store.posten.length > 0) {
          const a = await store.fragen(
            "Set ins Projekt übernehmen",
            `Das Set „${set.name}“ hat ${vorlagen.length} Zeichen. Das aktuelle Projekt ersetzen oder ergänzen?`,
            [
              { id: "abbrechen", label: "Abbrechen" },
              { id: "ersetzen", label: "Ersetzen" },
              { id: "ergaenzen", label: "Ergänzen", primaer: true },
            ],
          );
          if (a === "abbrechen") return;
          ergaenzen = a === "ergaenzen";
        }
        const neu = store.setUebernehmen(set.name, vorlagen, ergaenzen);
        store.startseite = false;
        const schon = vorlagen.length - neu;
        store.hinweis(
          `Set „${set.name}“: ${neu} Zeichen hinzugefügt${schon > 0 ? `, ${schon} waren schon im Projekt` : ""}`,
        );
      }
      if (fehlend.length > 0)
        await store.melden(
          `${fehlend.length} ${fehlend.length === 1 ? "Vorlage fehlt" : "Vorlagen fehlen"}`,
          `Sie liegen nicht im Vorlagenordner und wurden übersprungen:\n${fehlendeListe(fehlend)}`,
        );
      else if (vorlagen.length === 0) store.fehler(`Das Set „${set.name}“ enthält keine Zeichen.`);
    } catch (e) {
      store.fehler(`Set nicht lesbar: ${fehlerText(e)}`);
    }
  }

  /** Fragt, welche Uebersicht es sein soll, wenn es schon eine gibt. */
  async function kofferBeschriften(): Promise<void> {
    uebersicht.bereiten();
    let auswahl = !uebersicht.leer;
    // Ist die Liste nicht lesbar, zeigt der Dialog den Fehler
    if (!auswahl && istWeb) auswahl = await api.uebersichtenListe().then((l) => l.length > 0, () => true);
    if (auswahl) dialog = "uebersicht-wahl";
    else uebersicht.oeffnen();
  }

  function ausgabeOeffnen(): void {
    api.ordnerOeffnen(store.ausgabeOrdner).catch((e) => store.fehler(fehlerText(e)));
  }

  // ---------------------------------------------------------------------------------------------
  // Aktionen der Startseite
  // ---------------------------------------------------------------------------------------------

  async function startNeu(): Promise<void> {
    if (await store.neuesProjekt()) store.startseite = false;
  }

  /** Spiele-Dialog direkt ueber der Startseite; nach dem Schliessen ist sie wieder da. */
  function startSpiel(art: Spielart): void {
    spiel.artSetzen(art);
    dialog = "spiel";
  }

  async function startOnline(): Promise<void> {
    const spiele: { id: Spielart; label: string }[] = [];
    if (store.info?.online_bingo) spiele.push({ id: "bingo", label: "Bingo" });
    if (store.info?.online_memory) spiele.push({ id: "memory", label: "Memory" });
    if (store.info?.online_schiffe) spiele.push({ id: "quiz", label: "Schiffe versenken" });
    let art: Spielart | undefined = spiele[0]?.id;
    if (spiele.length > 1) {
      const antwort = await store.fragen("Online spielen", "Welches Spiel möchtest du leiten? Danach wählst du die Zeichen aus und klickst unten auf „Online spielen…“.", [
        { id: "abbrechen", label: "Abbrechen" },
        ...spiele,
      ]);
      art = spiele.find((s) => s.id === antwort)?.id;
    }
    if (art === undefined) return;
    onlineArt = art;
    startSpiel(art);
  }
</script>

{#snippet hilfe()}
  <HilfeMenu
    handbuch
    schriftenPruefen={() => (dialog = "schriften")}
    ueberZeigen={() => (dialog = "ueber")}
  />
{/snippet}

{#if !angemeldet}
  <Anmeldung {appName} angemeldet={nachAnmeldung} />
{:else if splash}
  <Splash />
{:else if !store.einstellungen}
  <div class="laden">
    {#if store.meldung?.art === "fehler"}
      <div class="hinweis fehler">{store.meldung.text}</div>
    {:else}
      <span class="muted">Lade …</span>
    {/if}
  </div>
{:else if uebersichtZeigen && uebersicht.u}
  <UebersichtSeite {schmal} gesperrt={dialog !== null || touren.aktiv !== null} {hilfe} />
{:else if store.startseite}
  <Startseite
    {appName}
    projektOffen={store.posten.length > 0 && (!touren.aktiv || touren.aktiv === "startseite")}
    projektFortsetzen={() => (store.startseite = false)}
    neuesProjekt={startNeu}
    projektOeffnen={projektLaden}
    {kofferBeschriften}
    spielOeffnen={startSpiel}
    onlineSpielen={startOnline}
    {ordnerWaehlen}
    {ausgabeOeffnen}
    einstellungen={() => (dialog = "einstellungen")}
    {abmelden}
    {hilfe}
  />
{:else}
  <div class="app">
    <header class="leiste">
      <button class="zur-startseite" onclick={() => (store.startseite = true)} title="Zurück zur Startseite" data-tour="zur-startseite">
        <img src={logo} alt="" />Startseite
      </button>
      <strong class="titel">{appName}</strong>
      <span class="muted version">v{store.info?.version}</span>
      <div class="gruppe">
        {#if !istWeb}<button onclick={ordnerWaehlen} title={store.vorlagenOrdner}>Vorlagenordner…</button>{/if}
        <button onclick={() => store.katalogNeuLaden()} title="Vorlagen neu einlesen (F5)">Neu laden</button>
      </div>
      <div class="gruppe" data-tour="layout">
      <div class="gruppe segment" role="group" aria-label="Layout">
        <button class:aktiv={store.config.layout === "s2"} onclick={() => layoutSetzen("s2")} title="Einzelschild">S2</button>
        <button class:aktiv={store.config.layout === "s1"} onclick={() => layoutSetzen("s1")} title="Doppelschild mit Schreiblinien">S1</button>
      </div>
      <label class="gruppe">
        <span class="muted modus-label">Standard-Modus</span>
        <select bind:value={store.einstellungen.standard_modus} onchange={() => store.speichern()}>
          {#each store.info?.modi ?? [] as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
        </select>
      </label>
      </div>
      <span class="spacer"></span>
      <div class="gruppe">
        <div class="gruppe" data-tour="projekt-dateien">
          <button onclick={projektLaden}>Projekt öffnen…</button>
          <button onclick={projektSpeichern} disabled={store.posten.length === 0}>Projekt speichern…</button>
        </div>
        {#if !istWeb}
          <button
            onclick={ausgabeOeffnen}
            title="Ordner mit allen Exporten öffnen: {store.ausgabeOrdner}"
          >
            Ausgabeordner
          </button>
        {/if}
        <button onclick={() => (dialog = "einstellungen")} data-tour="einstellungen">Einstellungen</button>
        <button class="primary" onclick={exportOeffnen} disabled={store.posten.length === 0} data-tour="export">
          Exportieren ({store.anzahlZeichen})
        </button>
        {#if istWeb}<button onclick={abmelden} title="Sitzung beenden">Abmelden</button>{/if}
        {@render hilfe()}
      </div>
    </header>

    {#if schmal}
      <nav class="reiter" aria-label="Bereich">
        {#each BEREICHE as b (b.id)}
          <button class:aktiv={store.bereich === b.id} onclick={() => (store.bereich = b.id)}>
            {b.label}{#if b.id === "auftrag"}&nbsp;({store.posten.length}){/if}
          </button>
        {/each}
      </nav>
    {/if}
    <main
      class:schmal
      data-bereich={store.bereich}
      bind:this={hauptEl}
      style:grid-template-columns={schmal
        ? null
        : `${ob?.kategorien_px ?? 240}px ${GRENZEN.trenner}px minmax(${GRENZEN.mitteMin}px, 1fr) ${GRENZEN.trenner}px ${ob?.vorschau_px ?? 400}px`}
    >
      <aside class="panel kategorien" data-tour="kategorien">
        <div class="panel-head"><h2>Kategorien</h2></div>
        <div class="panel-body baum">
          {#if store.katalog}
            <KategorieBaum kategorie={store.katalog} gewaehlt={store.kategoriePfad} waehle={(p) => (store.kategoriePfad = p)} />
          {:else if store.katalogFehler}
            <div class="hinweis fehler">{store.katalogFehler}</div>
            <button onclick={ordnerWaehlen}>Ordner wählen…</button>
          {/if}
          {#if store.katalogHinweis}
            <div class="hinweis">{store.katalogHinweis}</div>
          {/if}
          {#if store.info}
            <div class="linie"></div>
            <button class="ghost blanko" class:aktiv={store.kategoriePfad === "#blanko"} onclick={() => (store.kategoriePfad = "#blanko")}>
              {store.info.blanko.name}
            </button>
          {/if}
        </div>
      </aside>
      <Trenner
        richtung="spalte"
        ziehen={kategorienZiehen}
        ende={() => store.speichern()}
        zuruecksetzen={() => ob && standard() && (ob.kategorien_px = standard()!.kategorien_px)}
      />
      <div
        class="mitte"
        bind:this={mitteEl}
        style:grid-template-rows={schmal
          ? null
          : `minmax(120px, ${ob?.vorlagen_anteil ?? 0.5}fr) ${GRENZEN.trenner}px minmax(120px, ${1 - (ob?.vorlagen_anteil ?? 0.5)}fr)`}
      >
        <div class="oben" data-tour="vorlagen"><VorlagenGrid {schmal} /></div>
        <Trenner
          richtung="zeile"
          ziehen={anteilZiehen}
          ende={() => store.speichern()}
          zuruecksetzen={() => ob && standard() && (ob.vorlagen_anteil = standard()!.vorlagen_anteil)}
        />
        <div class="unten" data-tour="auftrag"><AuftragListe /></div>
      </div>
      <Trenner
        richtung="spalte"
        ziehen={vorschauZiehen}
        ende={() => store.speichern()}
        zuruecksetzen={() => ob && standard() && (ob.vorschau_px = standard()!.vorschau_px)}
      />
      <aside class="rechts" data-tour="vorschau"><Vorschau /></aside>
    </main>
  </div>
{/if}

<!-- Laden-Ansicht zeigt Fehler selbst -->
{#if store.meldung && angemeldet && !splash && store.einstellungen}
  <div class="meldung hinweis" class:fehler={store.meldung.art === "fehler"} class:info={store.meldung.art === "info"}>
    {store.meldung.text}
    <button class="ghost icon" onclick={() => (store.meldung = null)} aria-label="Meldung schließen">✕</button>
  </div>
{/if}

{#if dialog === "einstellungen"}
  <EinstellungenDialog schliessen={() => (dialog = null)} />
{:else if dialog === "export"}
  <ExportDialog schliessen={() => (dialog = null)} />
{:else if dialog === "spiel"}
  <SpielDialog
    online={spielOnline}
    schliessen={() => {
      dialog = null;
      onlineArt = null;
    }}
  />
{:else if dialog === "ueber"}
  <UeberDialog schliessen={() => (dialog = null)} />
{:else if dialog === "schriften"}
  <SchriftenDialog schliessen={() => (dialog = null)} />
{:else if dialog === "projekt-oeffnen"}
  <ProjektWahl
    titel="Projekt öffnen"
    schliessen={() => (dialog = null)}
    uebernehmen={([g]) => {
      dialog = null;
      void projektUebernehmen(g.session, g.projekt.name);
    }}
    setOeffnen={(s) => {
      dialog = null;
      void setUebernehmen(s);
    }}
  />
{:else if dialog === "projekt-speichern"}
  <SpeichernDialog
    art="Projekt"
    vorgabe={store.projektName}
    beispiel="z. B. OV Musterstadt"
    vorhandene={() => api.projekteListe()}
    ablegen={(name, ueberschreiben) => api.projektSpeichern(name, store.session(), ueberschreiben)}
    alsDatei={(name) => jsonSpeichernUnter(store.session(), `${name}.tzdg.json`, PROJEKT_FILTER)}
    fertig={(g) => {
      store.projektName = g.name;
      store.hinweis(`Projekt gespeichert: ${g.name}`);
    }}
    schliessen={() => (dialog = null)}
  >
    Das Projekt steht danach unter „Projekt öffnen…“ und beim Beschriften der Sortierkoffer zur Auswahl, für alle mit
    dem Zugangscode.
  </SpeichernDialog>
{:else if dialog === "uebersicht-wahl"}
  <UebersichtWahl
    start
    fertig={() => {
      dialog = null;
      uebersicht.oeffnen();
    }}
    schliessen={() => (dialog = null)}
  />
{:else if dialog === "massblatt"}
  <MassblattAnsicht spec={store.beispielZeichen.spec} schliessen={() => (dialog = null)} />
{/if}

{#if touren.aktiv && !splash}
  <Tour schritte={touren.schritte} ende={tourEnde} dialogSetzen={tourDialog} />
{/if}

<Rueckfrage />

<svelte:window onkeydown={(e) => e.key === "F5" && (e.preventDefault(), neuEinlesen())} />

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
    gap: 8px;
    padding: 8px;
  }
  .leiste {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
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
    margin-left: -6px;
  }
  .gruppe {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .segment button {
    border-radius: 0;
    margin-left: -1px;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
  }
  .segment button:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  /* Schwebend, damit sich das Layout nicht verschiebt */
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
    font-size: 13px;
    padding: 8px 12px;
  }
  .meldung.info {
    background: var(--accent-soft);
    color: var(--text);
  }
  .meldung button {
    margin-left: auto;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
  }
  .baum {
    padding: 4px;
  }
  .linie {
    border-top: 1px solid var(--border);
    margin: 6px 0;
  }
  .blanko {
    width: 100%;
    text-align: left;
  }
  .blanko.aktiv {
    background: var(--accent-soft);
  }
  .mitte {
    display: grid;
    min-height: 0;
    min-width: 0;
  }
  .oben,
  .unten,
  .rechts {
    min-height: 0;
    min-width: 0;
  }

  /* Telefon: ein Bereich je Reiter, Trenner entfallen (Grenze wie SCHMAL_MEDIA) */
  .reiter {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }
  .reiter button {
    padding: 8px 4px;
  }
  .reiter button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  main.schmal {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
  }
  main.schmal > :global(*),
  main.schmal .mitte > :global(*) {
    display: none;
  }
  main.schmal[data-bereich="vorschau"] > .rechts,
  main.schmal[data-bereich="vorlagen"] > .mitte,
  main.schmal[data-bereich="auftrag"] > .mitte,
  main.schmal[data-bereich="vorlagen"] .mitte > .oben,
  main.schmal[data-bereich="auftrag"] .mitte > .unten {
    display: grid;
  }
  main.schmal .mitte {
    grid-template-rows: minmax(0, 1fr);
  }
  main.schmal[data-bereich="kategorien"] > .kategorien {
    display: flex;
  }
  @media (max-width: 760px) {
    .app {
      padding: 6px;
      gap: 6px;
    }
    .leiste {
      gap: 6px;
    }
    /* Name und Version stehen am Telefon nur auf der Startseite */
    .leiste .titel,
    .leiste .version {
      display: none;
    }
    .modus-label {
      display: none;
    }
    .leiste .spacer {
      display: none;
    }
    .gruppe {
      flex-wrap: wrap;
    }
  }
</style>
