<script lang="ts">
  // Startseite des Spiele-Servers: Spiele drucken, online spielen oder eine Spielsitzung fortsetzen.
  import bildBingo from "../assets/start/bingo.webp";
  import bildBingoOnline from "../assets/start/bingo_online.webp";
  import bildBingoOnlineDunkel from "../assets/start/bingo_online_dunkel.webp";
  import bildMemory from "../assets/start/memory.webp";
  import bildMemoryDunkel from "../assets/start/memory_dunkel.webp";
  import bildMemoryOnline from "../assets/start/memory_online.webp";
  import bildMemoryOnlineDunkel from "../assets/start/memory_online_dunkel.webp";
  import bildSchiffe from "../assets/start/schiffe.webp";
  import bildSchiffeDunkel from "../assets/start/schiffe_dunkel.webp";
  import bildSchiffeOnline from "../assets/start/schiffe_online.webp";
  import bildSchiffeOnlineDunkel from "../assets/start/schiffe_online_dunkel.webp";
  import bildSitzungen from "../assets/start/sitzungen.webp";
  import HilfeMenu from "../components/HilfeMenu.svelte";
  import StartRahmen, { type StartAbschnitt } from "../components/StartRahmen.svelte";
  import type { Spielart } from "../lib/types";

  let {
    appName,
    drucken,
    online,
    sitzungen,
    einstellungen,
    ueberZeigen,
    abmelden,
  }: {
    appName: string;
    drucken: (art: Spielart) => void;
    online: (art: Spielart) => void;
    sitzungen: () => void;
    einstellungen: () => void;
    ueberZeigen: () => void;
    abmelden: () => void;
  } = $props();

  const abschnitte: StartAbschnitt[] = $derived([
    {
      titel: "Spiele drucken",
      karten: [
        {
          titel: "Bingo",
          text: "Spielerkarten, Ziehkarten und Kontrollliste zum Drucken.",
          bild: bildBingo,
          aktion: () => drucken("bingo"),
        },
        {
          titel: "Memory",
          text: "Kartenpaare aus Zeichen und Namen zum Ausschneiden.",
          bild: bildMemory,
          bildDunkel: bildMemoryDunkel,
          aktion: () => drucken("memory"),
        },
        {
          titel: "Schiffe versenken",
          text: "Spielblätter mit Zeichen im Raster, dazu die Lösungsseite.",
          bild: bildSchiffe,
          bildDunkel: bildSchiffeDunkel,
          aktion: () => drucken("quiz"),
        },
      ],
    },
    {
      titel: "Online am Handy spielen",
      karten: [
        {
          titel: "Online-Bingo",
          text: "Alle treten per QR-Code bei, du ziehst die Zeichen.",
          bild: bildBingoOnline,
          bildDunkel: bildBingoOnlineDunkel,
          aktion: () => online("bingo"),
        },
        {
          titel: "Online-Memory",
          text: "Alle decken reihum Karten auf, mit Namen oder eigenen Bildern.",
          bild: bildMemoryOnline,
          bildDunkel: bildMemoryOnlineDunkel,
          aktion: () => online("memory"),
        },
        {
          titel: "Schiffe versenken online",
          text: "Zwei Teams spielen gegeneinander, du leitest das Spiel.",
          bild: bildSchiffeOnline,
          bildDunkel: bildSchiffeOnlineDunkel,
          aktion: () => online("quiz"),
        },
        {
          titel: "Spielsitzungen",
          text: "Laufende Online-Spiele öffnen und weiter leiten oder löschen.",
          bild: bildSitzungen,
          aktion: sitzungen,
        },
      ],
    },
  ]);
</script>

{#snippet knoepfe()}
  <button onclick={einstellungen}>Einstellungen</button>
  <button onclick={abmelden} title="Sitzung beenden">Abmelden</button>
  <HilfeMenu {ueberZeigen} />
{/snippet}

<StartRahmen {appName} {knoepfe} {abschnitte} />
