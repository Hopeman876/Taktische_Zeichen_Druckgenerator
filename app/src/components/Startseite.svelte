<script lang="ts">
  // Startseite des Druckgenerators nach dem Laden: fragt, was gemacht werden soll, und fuehrt in den passenden Bereich.
  // Neue Funktion = neuer Eintrag in `zeichenKarten` bzw. `spielKarten` samt Bild in assets/start.
  import type { Snippet } from "svelte";
  import bildBingo from "../assets/start/bingo.webp";
  import bildKoffer from "../assets/start/koffer.webp";
  import bildDrucken from "../assets/start/drucken.webp";
  import bildFortsetzen from "../assets/start/fortsetzen.webp";
  import bildMemory from "../assets/start/memory.webp";
  import bildMemoryDunkel from "../assets/start/memory_dunkel.webp";
  import bildOnline from "../assets/start/online.webp";
  import bildOnlineDunkel from "../assets/start/online_dunkel.webp";
  import bildProjekt from "../assets/start/projekt.webp";
  import bildSchiffe from "../assets/start/schiffe.webp";
  import bildSchiffeDunkel from "../assets/start/schiffe_dunkel.webp";
  import { istWeb } from "../lib/api";
  import { store } from "../lib/store.svelte";
  import type { Spielart } from "../lib/types";
  import StartRahmen, { type StartKarte } from "./StartRahmen.svelte";

  let {
    appName,
    projektOffen,
    projektFortsetzen,
    neuesProjekt,
    projektOeffnen,
    kofferBeschriften,
    spielOeffnen,
    onlineSpielen,
    ordnerWaehlen,
    ausgabeOeffnen,
    einstellungen,
    abmelden,
    hilfe,
  }: {
    appName: string;
    /** Sind schon Zeichen im Projekt? Dann gibt es „Projekt fortsetzen“. */
    projektOffen: boolean;
    projektFortsetzen: () => void;
    neuesProjekt: () => void;
    projektOeffnen: () => void;
    kofferBeschriften: () => void;
    spielOeffnen: (art: Spielart) => void;
    onlineSpielen: () => void;
    ordnerWaehlen: () => void;
    ausgabeOeffnen: () => void;
    einstellungen: () => void;
    abmelden: () => void;
    /** ?-Menue (gehoert zur App, weil es Dialoge und Tour oeffnet). */
    hilfe: Snippet;
  } = $props();

  const zeichenKarten: StartKarte[] = $derived([
    ...(projektOffen
      ? [
          {
            titel: "Projekt fortsetzen",
            text: `Weiter mit dem geöffneten Projekt (${store.anzahlZeichen} Zeichen).`,
            bild: bildFortsetzen,
            aktion: projektFortsetzen,
          },
        ]
      : []),
    {
      titel: "Neues Projekt",
      text: "Zeichen auswählen, beschriften und als PDF oder PNG ausgeben.",
      bild: bildDrucken,
      aktion: neuesProjekt,
    },
    {
      titel: "Projekt öffnen",
      text: "Ein gespeichertes Projekt laden und dort weitermachen.",
      bild: bildProjekt,
      aktion: projektOeffnen,
    },
    {
      titel: "Sortierkoffer beschriften",
      text: "Übersichtsblatt und seitliche Beschriftungen für deine Koffer erstellen.",
      bild: bildKoffer,
      aktion: kofferBeschriften,
    },
  ]);

  /** Online-Spiele gibt es nur in der Web-Version und je Spiel abschaltbar. */
  const onlineSpiele = $derived(
    [store.info?.online_bingo ? "Bingo" : "", store.info?.online_schiffe ? "Schiffe versenken" : "", store.info?.online_memory ? "Memory" : ""].filter(Boolean),
  );

  const spielKarten: StartKarte[] = $derived([
    {
      titel: "Memory",
      text: "Kartenpaare aus Zeichen und Namen zum Ausschneiden.",
      bild: bildMemory,
      bildDunkel: bildMemoryDunkel,
      aktion: () => spielOeffnen("memory"),
    },
    {
      titel: "Schiffe versenken",
      text: "Spielblätter mit Zeichen im Raster, dazu die Lösungsseite.",
      bild: bildSchiffe,
      bildDunkel: bildSchiffeDunkel,
      aktion: () => spielOeffnen("quiz"),
    },
    {
      titel: "Bingo",
      text: "Spielerkarten, Ziehkarten und Kontrollliste zum Drucken.",
      bild: bildBingo,
      aktion: () => spielOeffnen("bingo"),
    },
    ...(onlineSpiele.length > 0
      ? [
          {
            titel: "Online spielen",
            text: `${new Intl.ListFormat("de", { type: "disjunction" }).format(onlineSpiele)} am Handy, du leitest das Spiel.`,
            bild: bildOnline,
            bildDunkel: bildOnlineDunkel,
            aktion: onlineSpielen,
          },
        ]
      : []),
  ]);
</script>

{#snippet knoepfe()}
  {#if !istWeb}
    <button onclick={ordnerWaehlen} title={store.vorlagenOrdner}>Vorlagenordner…</button>
    <button onclick={ausgabeOeffnen} title="Ordner mit allen Exporten öffnen: {store.ausgabeOrdner}">Ausgabeordner</button>
  {/if}
  <button onclick={einstellungen}>Einstellungen</button>
  {#if istWeb}<button onclick={abmelden} title="Sitzung beenden">Abmelden</button>{/if}
  {@render hilfe()}
{/snippet}

<StartRahmen
  {appName}
  {knoepfe}
  abschnitte={[
    { titel: "Zeichen drucken", karten: zeichenKarten },
    { titel: "Spiele für die Ausbildung", klein: true, karten: spielKarten },
  ]}
/>
