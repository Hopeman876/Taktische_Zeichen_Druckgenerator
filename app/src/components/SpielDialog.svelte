<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { api, fehlerText, istSpieleServer, istWeb, zeichenSets, type ZeichenSet } from "../lib/api";
  import { leitungsLink, MAX_BEZEICHNUNG, MODI as BINGO_MODI, sitzungAnlegen, type BingoModus } from "../lib/bingo";
  import * as schiffe from "../lib/schiffe";
  import * as memory from "../lib/memory";
  import { paarbildAdresse, paarbilder } from "../lib/paarbilder.svelte";
  import HilfeMenu from "./HilfeMenu.svelte";
  import BingoSitzungen from "./BingoSitzungen.svelte";
  import PaarbildDialog from "./PaarbildDialog.svelte";
  import PaarbilderVerwalten from "./PaarbilderVerwalten.svelte";
  import ZeichenSetsVerwalten from "./ZeichenSetsVerwalten.svelte";
  import { exportOeffnen, ordnerWaehlen } from "../lib/plattform";
  import { alsSpielZeichen, vorlagenAufloesen, zeichenAusPosten, type GelesenesZeichen } from "../lib/setdatei";
  import { spiel, vorlagenSchluessel, type GewaehltesZeichen } from "../lib/spiel.svelte";
  import { findeKategorie, store } from "../lib/store.svelte";
  import { filtereVorlagen, SUCHE_VERZOEGERUNG_MS } from "../lib/suche";
  import { wartefensterOeffnen } from "../lib/wartefenster";
  import type { SpielBereich, TourBereich } from "../lib/tour";
  import type {
    DruckConfig,
    ExportBericht,
    Fortschritt,
    Kategorie,
    Spielart,
    SpielVorschauAntwort,
    VorlageInfo,
  } from "../lib/types";
  import Miniatur from "./Miniatur.svelte";
  import VirtuellesRaster from "./VirtuellesRaster.svelte";
  import ZufallDialog from "./ZufallDialog.svelte";
  import DruckOptionen from "../spiele/DruckOptionen.svelte";

  // alsSeite: im Spiele-Server ist der Dialog die ganze Seite (ohne Schliessen)
  // online: fuer ein Online-Spiel geoeffnet (Startseite); sonst zum Drucken
  // beschaeftigt: Drucken oder Online-Start laeuft, die Seite soll jetzt nicht verlassen werden
  let {
    schliessen = () => {},
    alsSeite = false,
    online = false,
    beschaeftigt = $bindable(false),
  }: { schliessen?: () => void; alsSeite?: boolean; online?: boolean; beschaeftigt?: boolean } = $props();

  /** Bereich auf schmalen Bildschirmen (Telefon): je ein Bereich mit eigener Scrollflaeche. */
  const BEREICHE: { id: SpielBereich; label: string }[] = [
    { id: "waehlen", label: "Vorlagen" },
    { id: "auswahl", label: "Auswahl" },
    { id: "vorschau", label: "Vorschau" },
  ];

  /** Online wird nichts gedruckt: ohne Vorschau der Druckboegen. */
  const bereiche = $derived(online ? BEREICHE.filter((b) => b.id !== "vorschau") : BEREICHE);
  const bereich = $derived(online && spiel.bereich === "vorschau" ? "waehlen" : spiel.bereich);

  // ---------------------------------------------------------------------------------------------
  // Zeichen-Sets: Auswahl unter einem Namen speichern und wieder laden
  // ---------------------------------------------------------------------------------------------

  /** Eintrag der Liste, der statt eines Sets das offene Projekt uebernimmt. */
  const PROJEKT_WAHL = "projekt";
  let sets = $state<ZeichenSet[]>([]);
  let setId = $state<number | null>(null);
  let setName = $state("");
  let setSpeichernOffen = $state(false);
  let setMeldung = $state<string | null>(null);
  /** Auswahl (Reihenfolge der Schluessel), auf die sich Meldung und gewaehltes Set beziehen. */
  const auswahlStand = $derived(spiel.auswahl.map((z) => vorlagenSchluessel(z.info)).join("\n"));
  let setStand: string | null = null;

  /** Meldung zum Set zeigen; sie verschwindet, sobald sich die Auswahl danach aendert. */
  function setMelden(text: string): void {
    setMeldung = text;
    setStand = auswahlStand;
  }

  // Auswahl geaendert (Zeichen dazu/weg, Leeren, Mischen, Zufall): Meldung und Set-Auswahl gelten nicht mehr
  $effect(() => {
    const stand = auswahlStand;
    untrack(() => {
      if (setStand === null || stand === setStand) return;
      setStand = null;
      setMeldung = null;
      setId = null;
    });
  });

  async function setsLaden(): Promise<void> {
    try {
      sets = await zeichenSets.liste();
    } catch (e) {
      setMelden(fehlerText(e));
    }
  }
  void setsLaden();

  /** Fragt bei vorhandener Auswahl, ob sie ersetzt oder ergaenzt wird; `null` = abgebrochen. */
  async function ergaenzenFragen(titel: string): Promise<boolean | null> {
    if (spiel.auswahl.length === 0) return false;
    const a = await store.fragen(titel, "Die aktuelle Auswahl ersetzen oder ergänzen?", [
      { id: "abbrechen", label: "Abbrechen" },
      { id: "ergaenzen", label: "Ergänzen" },
      { id: "ersetzen", label: "Ersetzen", primaer: true },
    ]);
    return a === "abbrechen" ? null : a === "ergaenzen";
  }

  const fehlendText = (namen: string[]): string =>
    namen.length === 0 ? "" : ` ${namen.length} Vorlage(n) fehlen: ${namen.join(", ")}`;
  const neuText = (neu: number, ergaenzen: boolean): string =>
    ergaenzen ? `ergänzt (${neu} neue Zeichen).` : `geladen (${neu} Zeichen).`;

  async function setUebernehmen(id: number): Promise<void> {
    const ergaenzen = await ergaenzenFragen("Set laden");
    if (ergaenzen === null) {
      setId = null;
      return;
    }
    try {
      const inhalt = await zeichenSets.laden(id, store.vorlagenOrdner);
      const neu = spiel.uebernehmen(inhalt.zeichen, store.katalog, ergaenzen);
      // Eine ergaenzte Auswahl ist nicht mehr dieses Set, sonst ersetzte "Speichern" es versehentlich
      setName = ergaenzen ? "" : inhalt.name;
      if (ergaenzen) setId = null;
      setMelden(`Set „${inhalt.name}“ ${neuText(neu, ergaenzen)}${fehlendText(inhalt.fehlend)}`);
    } catch (e) {
      setId = null;
      setMelden(fehlerText(e));
    }
  }

  /** Zeichen des offenen Projekts (nur Druckgenerator), jede Vorlage einmal, ohne Blanko-Schilder. */
  const projektZeichen = $derived(istSpieleServer ? [] : zeichenAusPosten(store.posten));
  const projektAnzahl = $derived(alsSpielZeichen(projektZeichen).length);

  async function projektUebernehmen(): Promise<void> {
    const ergaenzen = await ergaenzenFragen("Offenes Projekt übernehmen");
    if (ergaenzen === null) return;
    try {
      const { gefunden, fehlend } = await vorlagenAufloesen($state.snapshot(projektZeichen) as GelesenesZeichen[]);
      const neu = spiel.uebernehmen(alsSpielZeichen(gefunden), store.katalog, ergaenzen);
      setName = ergaenzen ? "" : store.projektName;
      setMelden(`Projekt ${neuText(neu, ergaenzen)}${fehlendText(fehlend.map((z) => z.name))}`);
    } catch (e) {
      setMelden(fehlerText(e));
    }
  }

  async function setSpeichern(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    try {
      const r = await zeichenSets.speichern(setName, spiel.zeichen(), store.vorlagenOrdner);
      setSpeichernOffen = false;
      await setsLaden();
      setId = r.id;
      setMelden(`Set „${r.name}“ gespeichert`);
    } catch (err) {
      setMelden(fehlerText(err));
    }
  }

  let setsVerwaltenOffen = $state(false);

  /** Nach Umbenennen/Loeschen in der Verwaltung: Liste neu laden, Auswahl ggf. zuruecksetzen. */
  async function setsGeaendert(): Promise<void> {
    await setsLaden();
    if (setId !== null && !sets.some((x) => x.id === setId)) setId = null;
  }

  /** Aufloesung der Seitenvorschau und der vergroesserten Ansicht (dpi). */
  const VORSCHAU_DPI = 90;
  const GROSS_DPI = 200;
  const VORSCHAU_VERZOEGERUNG_MS = 300;
  const MINIATUR_PX = 96;
  const AUSWAHL_MINIATUR_PX = 36; // muss zur Breite von .mini-klein passen
  const KACHEL_MIN_PX = 104;
  /** Hoehe einer Kachel ueber das quadratische Bild hinaus: Polster, Abstand, zwei Namenszeilen. */
  const KACHEL_ZUSATZ_PX = 34;
  /** Abstand zum Listenrand, ab dem beim Ziehen gescrollt wird, und Schrittweite (px). */
  const ZIEH_RAND_PX = 28;
  const ZIEH_SCROLL_PX = 12;

  // ---------------------------------------------------------------------------------------------
  // Auswahl der Zeichen
  // ---------------------------------------------------------------------------------------------

  let kategoriePfad = $state("");
  /** Inhalt des Suchfelds (sofort sichtbar) und der verzoegert uebernommene Suchtext. */
  let eingabe = $state("");
  let suche = $state("");
  $effect(() => {
    const e = eingabe;
    const t = setTimeout(() => (suche = e), SUCHE_VERZOEGERUNG_MS);
    return () => clearTimeout(t);
  });

  /** Kategorien als flache Liste fuer das Auswahlfeld (eingerueckt nach Tiefe). */
  function flach(k: Kategorie, tiefe = 0): { pfad: string; label: string }[] {
    const eigene = { pfad: k.pfad, label: `${" ".repeat(tiefe)}${k.name} (${k.anzahl_gesamt})` };
    return [eigene, ...k.unterkategorien.flatMap((u) => flach(u, tiefe + 1))];
  }

  function sammle(k: Kategorie | null): VorlageInfo[] {
    return k ? [...k.vorlagen, ...k.unterkategorien.flatMap(sammle)] : [];
  }

  const kategorien = $derived(store.katalog ? flach(store.katalog) : []);
  const alle = $derived(sammle(findeKategorie(store.katalog, kategoriePfad)));
  const vorlagen = $derived(filtereVorlagen(alle, suche));

  /** Klick auf ein Zeichen: entfernen oder hinzufuegen (ggf. nach Rueckfrage zur Anzahl). */
  async function umschalten(v: VorlageInfo): Promise<void> {
    if (spiel.enthaelt(v)) {
      spiel.entfernen(v);
      return;
    }
    // Online-Memory: die Anzahl ist nur ein Vorschlag, die Paare werden je Runde festgelegt
    if (spiel.auswahl.length >= spiel.anzahl && !spiel.automatischErhoehen && !onlineMemory) {
      const neu = spiel.auswahl.length + 1;
      const antwort = await store.fragen(
        "Mehr Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben und bereits ${spiel.auswahl.length} ausgewählt. ` +
          `Soll die Anzahl auf ${neu} erhöht werden?`,
        [
          { id: "nein", label: "Nicht hinzufügen" },
          { id: "ja", label: `Auf ${neu} erhöhen`, primaer: true },
          { id: "immer", label: "Erhöhen, nicht mehr fragen" },
        ],
      );
      if (antwort === "nein") return;
      if (antwort === "immer") spiel.automatischErhoehen = true;
    }
    spiel.hinzufuegen(v);
    if (spiel.auswahl.length > spiel.anzahl) spiel.anzahl = spiel.auswahl.length;
  }

  async function auswahlLeeren(): Promise<void> {
    if (await store.bestaetigen("Auswahl leeren", "Alle gewählten Zeichen entfernen?", "Leeren")) spiel.leeren();
  }

  // ---------------------------------------------------------------------------------------------
  // Reihenfolge der Auswahl: Mischen, Ziehen am Griff, Pfeile (auch Alt + Pfeiltaste)
  // ---------------------------------------------------------------------------------------------

  let zufallOffen = $state(false);
  let auswahlListe: HTMLDivElement | undefined = $state();
  let fussLeiste: HTMLElement | undefined = $state();
  /** Position des gerade gezogenen Eintrags (null = es wird nicht gezogen). */
  let ziehIndex = $state<number | null>(null);

  function ziehStart(e: PointerEvent, i: number): void {
    if (exportLaeuft || e.button !== 0) return;
    e.preventDefault();
    ziehIndex = i;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  /** Naechstes Element, das wirklich scrollt: am PC die Liste selbst, am Telefon die ganze Seite. */
  function scrollBereich(el: HTMLElement): HTMLElement {
    for (let p: HTMLElement | null = el; p; p = p.parentElement) {
      const o = getComputedStyle(p).overflowY;
      if ((o === "auto" || o === "scroll") && p.scrollHeight > p.clientHeight) return p;
    }
    return (document.scrollingElement as HTMLElement | null) ?? document.documentElement;
  }

  /** Verschiebt den gezogenen Eintrag auf die Zeile unter dem Zeiger; scrollt am sichtbaren Rand. */
  function ziehBewegen(e: PointerEvent): void {
    if (ziehIndex === null || !auswahlListe) return;
    const bereich = scrollBereich(auswahlListe);
    const istSeite = bereich === document.scrollingElement || bereich === document.documentElement;
    const liste = auswahlListe.getBoundingClientRect();
    const sicht = istSeite ? { top: 0, bottom: window.innerHeight } : bereich.getBoundingClientRect();
    // Am Telefon bleibt die Fusszeile unten stehen und verdeckt den Rand der Liste
    const fussOben = fussLeiste?.getBoundingClientRect().top ?? Infinity;
    const oben = Math.max(liste.top, sicht.top);
    const unten = Math.min(liste.bottom, sicht.bottom, fussOben);
    if (e.clientY < oben + ZIEH_RAND_PX) bereich.scrollTop -= ZIEH_SCROLL_PX;
    else if (e.clientY > unten - ZIEH_RAND_PX) bereich.scrollTop += ZIEH_SCROLL_PX;
    const zeilen = [...auswahlListe.querySelectorAll<HTMLElement>(".eintrag")];
    if (zeilen.length === 0) return;
    let ziel = e.clientY < zeilen[0].getBoundingClientRect().top ? 0 : zeilen.length - 1;
    for (let j = 0; j < zeilen.length; j++) {
      if (e.clientY <= zeilen[j].getBoundingClientRect().bottom) {
        ziel = j;
        break;
      }
    }
    if (ziel !== ziehIndex) {
      spiel.verschieben(ziehIndex, ziel);
      ziehIndex = ziel;
    }
  }

  function ziehEnde(): void {
    ziehIndex = null;
  }

  /** Alt + Pfeil hoch/runter verschiebt den Eintrag um einen Platz. */
  function tasteZeile(e: KeyboardEvent, i: number): void {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    spiel.verschieben(i, e.key === "ArrowUp" ? i - 1 : i + 1);
  }

  /** Bezeichnung und Beschreibung des Spiels; gewaehlt wird es auf der Startseite. */
  const spielInfo = $derived(store.info?.spiele.find((s) => s.id === spiel.art));

  /** Touren im ?-Menue: nur, was zum geoeffneten Spiel gehoert. */
  const ONLINE_TOUR: Partial<Record<Spielart, TourBereich>> = {
    bingo: "online-bingo",
    quiz: "online-schiffe",
    memory: "online-memory",
  };
  const hilfeBereiche = $derived<TourBereich[]>([(online ? ONLINE_TOUR[spiel.art] : undefined) ?? "spiele"]);
  const ONLINE_BESCHREIBUNG: Partial<Record<Spielart, string>> = {
    bingo: "Zeichen wählen und unten starten. Feldgröße und Joker legst du danach auf der Seite der Spielleitung fest.",
    quiz: "Zeichen wählen und unten starten. Danach treten zwei Teams am Handy gegeneinander an.",
    memory: "Zeichen wählen, bei Bedarf Bilder hinterlegen und unten starten. Wie viele Paare ausliegen, legst du danach je Runde fest.",
  };
  const beschreibung = $derived((online ? ONLINE_BESCHREIBUNG[spiel.art] : undefined) ?? spielInfo?.beschreibung);
  const titel = $derived(`${spielInfo?.label ?? "Spiele"}${online ? " online" : ""}`);

  // ---------------------------------------------------------------------------------------------
  // Standard-Anzahl und Quiz-Spalten
  // ---------------------------------------------------------------------------------------------

  /** Obergrenze der Quiz-Spalten (A4 quer); der Kern prueft sie ebenfalls. */
  const QUIZ_SPALTEN_MAX = 12;
  const QUIZ_SPALTEN_STANDARD = 8;
  /** Online-Memory: Vorschlag fuer zwei Runden mit je 8 Paaren. */
  const MEMORY_ONLINE_ANZAHL = 16;

  $effect(() => {
    // Standard der Spielart (Memory: mind. 2 volle Seitenbloecke, Quiz: 1 volle Seite, Bingo: 2 x Felder) folgt den Einstellungen
    const art = spiel.art;
    const config = $state.snapshot(store.config) as DruckConfig;
    if (online && art === "memory") {
      if (!spiel.anzahlManuell) spiel.anzahl = MEMORY_ONLINE_ANZAHL;
      return;
    }
    api
      .spielRaster(art, config, 0)
      .then((r) => {
        if (art === spiel.art && !spiel.anzahlManuell) spiel.anzahl = r.standard_anzahl;
      })
      .catch(() => {});
  });

  /** Bingo: Feldgroessen, Grenzen der Spielerkarten und des Startwerts (der Kern prueft ebenfalls). */
  const BINGO_FELDER = [3, 4, 5];
  const BINGO_KARTEN_MAX = 500;
  const STARTWERT_MAX = 999_999;

  /** Ganzzahl in [min, max], sonst `ersatz`. */
  function begrenzt(wert: unknown, min: number, max: number, ersatz: number): number {
    const n = Math.round(Number(wert));
    return Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : ersatz;
  }

  function bingoGeaendert(): void {
    const c = store.config.spiel;
    c.bingo_karten = begrenzt(c.bingo_karten, 1, BINGO_KARTEN_MAX, 1);
    c.bingo_startwert = begrenzt(c.bingo_startwert, 0, STARTWERT_MAX, 1);
    store.speichern();
  }

  /** Neuer zufaelliger Startwert: andere Karten. */
  function neuWuerfeln(): void {
    store.config.spiel.bingo_startwert = 1 + Math.floor(Math.random() * STARTWERT_MAX);
    store.speichern();
  }

  const bingoJokerMoeglich = $derived(store.config.spiel.bingo_feld % 2 === 1);

  function spaltenGeaendert(): void {
    const c = store.config.spiel;
    const n = Math.round(Number(c.quiz_spalten));
    c.quiz_spalten = Number.isFinite(n) ? Math.min(QUIZ_SPALTEN_MAX, Math.max(1, n)) : QUIZ_SPALTEN_STANDARD;
    store.speichern();
  }

  // ---------------------------------------------------------------------------------------------
  // Vorschau (Seiten blaettern, Klick vergroessert)
  // ---------------------------------------------------------------------------------------------

  let seite = $state(0);
  let vorschau = $state<SpielVorschauAntwort | null>(null);
  let vorschauFehler = $state<string | null>(null);
  let laedt = $state(false);
  let lauf = 0;

  $effect(() => {
    // Alles Gelesene hier loest eine neue Vorschau aus: Auswahl, Namen, Spielart, Einstellungen, Seite
    const art = spiel.art;
    const zeichen = spiel.zeichen();
    const config = $state.snapshot(store.config) as DruckConfig;
    const nr = seite;
    if (zeichen.length === 0) {
      vorschau = null;
      vorschauFehler = null;
      return;
    }
    const timer = setTimeout(async () => {
      const mein = ++lauf;
      laedt = true;
      try {
        const v = await api.spielVorschau(art, zeichen, config, nr, VORSCHAU_DPI);
        if (mein !== lauf) return;
        vorschau = v;
        vorschauFehler = null;
        if (nr >= v.seiten.length) seite = v.seiten.length - 1;
      } catch (e) {
        if (mein !== lauf) return;
        vorschau = null;
        vorschauFehler = fehlerText(e);
      } finally {
        if (mein === lauf) laedt = false;
      }
    }, VORSCHAU_VERZOEGERUNG_MS);
    return () => clearTimeout(timer);
  });

  const seitenAnzahl = $derived(vorschau?.seiten.length ?? 0);

  let gross = $state(false);
  let grossBild = $state<string | null>(null);
  let grossVoll = $state(false);

  async function vergroessern(): Promise<void> {
    gross = true;
    grossVoll = false;
    grossBild = null;
    try {
      const v = await api.spielVorschau(
        spiel.art,
        spiel.zeichen(),
        $state.snapshot(store.config) as DruckConfig,
        seite,
        GROSS_DPI,
      );
      grossBild = v.bild;
    } catch (e) {
      gross = false;
      vorschauFehler = fehlerText(e);
    }
  }

  // ---------------------------------------------------------------------------------------------
  // Drucken (Export als PDF)
  // ---------------------------------------------------------------------------------------------

  let exportLaeuft = $state(false);
  let fortschritt = $state<Fortschritt | null>(null);
  let bericht = $state<ExportBericht | null>(null);
  let exportFehler = $state<string | null>(null);

  let abmelden: (() => void) | null = null;
  api.aufFortschritt((f) => (fortschritt = f)).then((u) => (abmelden = u));
  onDestroy(() => abmelden?.());

  async function zielWaehlen(): Promise<void> {
    const o = await ordnerWaehlen("Ausgabeordner wählen", store.ausgabeOrdner);
    if (o && store.einstellungen) {
      store.einstellungen.ausgabe_ordner = o;
      store.speichern();
    }
  }

  /** Fragt bei abweichender Anzahl nach; `true` = drucken. */
  async function anzahlPruefen(): Promise<boolean> {
    const n = spiel.auswahl.length;
    if (spiel.status === "zu_wenig") {
      const a = await store.fragen(
        "Weniger Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben, aber nur ${n} ausgewählt. Trotzdem drucken?`,
        [
          { id: "zurueck", label: "Weitere auswählen" },
          { id: "drucken", label: "Trotzdem drucken", primaer: true },
        ],
      );
      return a === "drucken";
    }
    if (spiel.status === "zu_viel") {
      const a = await store.fragen(
        "Mehr Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben, aber ${n} ausgewählt. Soll die Anzahl auf ${n} erhöht werden?`,
        [
          { id: "zurueck", label: "Zurück" },
          { id: "drucken", label: `Auf ${n} erhöhen und drucken`, primaer: true },
        ],
      );
      if (a !== "drucken") return false;
      spiel.anzahl = n;
    }
    return true;
  }

  async function drucken(): Promise<void> {
    if (!(await anzahlPruefen())) return;
    exportLaeuft = true;
    exportFehler = null;
    bericht = null;
    fortschritt = null;
    try {
      bericht = await api.spielExportieren(
        spiel.auftrag($state.snapshot(store.config) as DruckConfig, store.ausgabeOrdner),
      );
    } catch (e) {
      exportFehler = fehlerText(e);
    } finally {
      exportLaeuft = false;
    }
  }

  function zu(): void {
    if (!exportLaeuft) schliessen();
  }

  // ---------------------------------------------------------------------------------------------
  // Online-Bingo, Schiffe versenken und Memory (nur Web-Version): Spielsitzung mit der Auswahl
  // anlegen, Leitung im neuen Tab
  // ---------------------------------------------------------------------------------------------

  /** Kleinste Karte (3 x 3 mit Joker) braucht so viele Zeichen. */
  const ONLINE_MIN_ZEICHEN = 8;
  const ONLINE_MINDESTENS: Record<Spielart, [string, number]> = {
    bingo: ["Online-Bingo", ONLINE_MIN_ZEICHEN],
    quiz: ["Schiffe versenken", schiffe.MIN_FELDER],
    memory: ["Online-Memory", memory.PAARE_MIN],
  };
  let onlineModus = $state<BingoModus>("vor_ort");
  let onlineBezeichnung = $state("");
  let onlineLaeuft = $state(false);
  $effect(() => {
    beschaeftigt = exportLaeuft || onlineLaeuft;
  });
  let sitzungenOffen = $state(false);

  let schiffeZiel = $state(schiffe.STANDARD_ZIEL);
  const onlineBingo = $derived(online && (istSpieleServer || !!store.info?.online_bingo) && spiel.art === "bingo");
  const onlineSchiffe = $derived(online && (istSpieleServer || !!store.info?.online_schiffe) && spiel.art === "quiz");
  const onlineMemory = $derived(online && (istSpieleServer || !!store.info?.online_memory) && spiel.art === "memory");
  let memoryModus = $state<memory.MemoryModus>("einzeln");
  /** Zeichen, dessen hinterlegtes Bild gerade bearbeitet wird. */
  let bildFuer = $state<GewaehltesZeichen | null>(null);
  let bilderOffen = $state(false);
  const mitBild = $derived(spiel.auswahl.filter((z) => paarbilder.fuer(z.info)).length);
  $effect(() => {
    if (onlineMemory) paarbilder.laden().catch((e) => (exportFehler = fehlerText(e)));
  });

  /** Schiffe versenken: Felder eines Blatts (Spalten x Standard-Zeilen). */
  const schiffeFelder = $derived(store.config.spiel.quiz_spalten * schiffe.STANDARD_ZEILEN);
  /** Vorschlag fuer mehrere Runden mit neu gemischten Zeichen: doppelt so viele wie Felder. */
  const schiffeVorschlag = $derived(2 * schiffeFelder);

  function schiffeVorschlagUebernehmen(): void {
    spiel.anzahl = schiffeVorschlag;
    spiel.anzahlManuell = true;
  }

  /** Legt die Spielsitzung an und liefert den Leitungslink. */
  async function onlineAnlegen(art: Spielart, bezeichnung: string): Promise<string> {
    const zeichen = spiel.zeichen();
    switch (art) {
      case "quiz":
        return leitungsLink(
          await schiffe.sitzungAnlegen(zeichen, bezeichnung, schiffeZiel, store.config.spiel.quiz_spalten),
          "schiffe",
        );
      case "memory":
        return leitungsLink(await memory.sitzungAnlegen(zeichen, bezeichnung, memoryModus), "memory");
      case "bingo":
        return leitungsLink(await sitzungAnlegen(zeichen, onlineModus, bezeichnung));
    }
  }

  async function onlineStarten(): Promise<void> {
    if (onlineLaeuft) return;
    const art = spiel.art;
    const [name, minimum] = ONLINE_MINDESTENS[art];
    if (spiel.auswahl.length < minimum) {
      exportFehler = `Für ${name} bitte mindestens ${minimum} Zeichen auswählen.`;
      return;
    }
    // Tab sofort öffnen (sonst blockiert der Browser das Popup nach dem await)
    const tab = wartefensterOeffnen();
    onlineLaeuft = true;
    exportFehler = null;
    try {
      const link = await onlineAnlegen(art, onlineBezeichnung.trim());
      onlineBezeichnung = "";
      if (tab) tab.location.href = link;
      else location.href = link;
    } catch (e) {
      tab?.close();
      exportFehler = fehlerText(e);
    } finally {
      onlineLaeuft = false;
    }
  }

  // Gleiche Namen auf Karten sind nicht unterscheidbar (z. B. nach Zufallsauswahl aus mehreren Ordnern)
  const kartenNamen = $derived(
    spiel.auswahl.map((z, i) => (z.name.trim() || vorschau?.namen[i] || z.info.name.replace(/_/g, " ")).toLowerCase()),
  );
  const doppelt = $derived.by(() => {
    const anzahl = new Map<string, number>();
    for (const n of kartenNamen) anzahl.set(n, (anzahl.get(n) ?? 0) + 1);
    return new Set(kartenNamen.flatMap((n, i) => ((anzahl.get(n) ?? 0) > 1 ? [i] : [])));
  });

  const aktuelleSeite = $derived(vorschau?.seiten[seite] ?? "");
  /** Online-Memory kommt mit weniger Zeichen aus als vorgeschlagen, dann fehlt nichts. */
  const genugOnline = $derived(onlineMemory && spiel.auswahl.length >= memory.PAARE_MIN);
  const statusText = $derived(
    genugOnline
      ? `${spiel.auswahl.length} gewählt`
      : spiel.status === "zu_wenig"
        ? `${spiel.auswahl.length} von ${spiel.anzahl} gewählt – es fehlen noch ${spiel.anzahl - spiel.auswahl.length}`
        : spiel.status === "zu_viel"
          ? `${spiel.auswahl.length} von ${spiel.anzahl} gewählt – ${spiel.auswahl.length - spiel.anzahl} mehr als angegeben`
          : `${spiel.auswahl.length} von ${spiel.anzahl} gewählt`,
  );
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key !== "Escape" || store.rueckfrage || zufallOffen) return;
    if (gross) gross = false;
    else if (!alsSeite) zu();
  }}
/>

<div class="overlay" class:seite={alsSeite} role="presentation" onclick={(e) => !alsSeite && e.target === e.currentTarget && zu()}>
  <div class="dialog" class:seite={alsSeite} role={alsSeite ? "region" : "dialog"} aria-modal={alsSeite ? undefined : true} aria-labelledby="spiel-titel">
    <header>
      <h3 id="spiel-titel" data-tour="spiel-art">{titel}</h3>
      {#if !alsSeite && !exportLaeuft}<HilfeMenu bereiche={hilfeBereiche} />{/if}
      {#if !alsSeite}<button class="ghost" onclick={zu} disabled={exportLaeuft} aria-label="Schließen">✕</button>{/if}
    </header>

    <div class="kopf" data-tour="spiel-anzahl">
      <span class="muted beschreibung">{beschreibung}</span>
      <label class="anzahl">
        <span>Anzahl Zeichen</span>
        <input
          type="number"
          min="1"
          step="1"
          bind:value={spiel.anzahl}
          oninput={() => (spiel.anzahlManuell = true)}
          disabled={exportLaeuft}
        />
      </label>
      {#if spiel.art === "quiz"}
        <label class="anzahl" title="Spalten des Spielblatts (A, B, C …); die Zeilen ergeben sich aus der Anzahl">
          <span>Spalten</span>
          <input
            type="number"
            min="1"
            max={QUIZ_SPALTEN_MAX}
            step="1"
            bind:value={store.config.spiel.quiz_spalten}
            onchange={spaltenGeaendert}
            disabled={exportLaeuft}
          />
        </label>
      {/if}
      <!-- Online legt die Spielleitung Feld und Joker je Runde fest -->
      {#if spiel.art === "bingo" && !online}
        <label class="anzahl" title="Felder je Zeile und Spalte der Spielerkarten">
          <span>Feld</span>
          <select bind:value={store.config.spiel.bingo_feld} onchange={bingoGeaendert} disabled={exportLaeuft}>
            {#each BINGO_FELDER as f (f)}<option value={f}>{f} × {f}</option>{/each}
          </select>
        </label>
        <label class="anzahl" title={bingoJokerMoeglich ? "Mittleres Feld ist frei (zählt als getroffen)" : "Bei 4 × 4 gibt es keine Mitte"}>
          <input
            type="checkbox"
            bind:checked={store.config.spiel.bingo_joker}
            onchange={bingoGeaendert}
            disabled={exportLaeuft || !bingoJokerMoeglich}
          />
          <span>Joker</span>
        </label>
        <label class="anzahl" title="Anzahl der Spielerkarten">
          <span>Spielerkarten</span>
          <input
            type="number"
            min="1"
            max={BINGO_KARTEN_MAX}
            step="1"
            bind:value={store.config.spiel.bingo_karten}
            onchange={bingoGeaendert}
            disabled={exportLaeuft}
          />
        </label>
        <label class="anzahl" title="Gleicher Startwert und gleiche Auswahl ergeben dieselben Karten (Nachdruck)">
          <span>Startwert</span>
          <input
            type="number"
            min="0"
            max={STARTWERT_MAX}
            step="1"
            bind:value={store.config.spiel.bingo_startwert}
            onchange={bingoGeaendert}
            disabled={exportLaeuft}
          />
        </label>
        <button onclick={neuWuerfeln} disabled={exportLaeuft} title="Neuen Startwert auslosen (andere Karten)">Neu würfeln</button>
      {/if}
      <!-- PC- und Web-App haben dafuer den Dialog „Einstellungen“ -->
      {#if istSpieleServer && !online}<DruckOptionen art={spiel.art} gesperrt={exportLaeuft} />{/if}
      <span class="status" class:warn={spiel.status !== "passt" && !genugOnline}>{statusText}</span>
    </div>

    <nav class="reiter" style:grid-template-columns="repeat({bereiche.length}, 1fr)" aria-label="Bereich">
      {#each bereiche as b (b.id)}
        <button class:aktiv={bereich === b.id} onclick={() => (spiel.bereich = b.id)}>
          {b.label}{#if b.id === "auswahl"}&nbsp;({spiel.auswahl.length}){/if}
        </button>
      {/each}
    </nav>
    <div class="inhalt" class:ohne-vorschau={online}>
      <section class="spalte waehlen" class:sichtbar={bereich === "waehlen"} data-tour="spiel-waehlen">
        <div class="leiste">
          <select bind:value={kategoriePfad} aria-label="Kategorie">
            {#each kategorien as k (k.pfad)}<option value={k.pfad}>{k.label}</option>{/each}
          </select>
          <input
            type="text"
            placeholder="Suchen…"
            bind:value={eingabe}
            onkeydown={(e) => e.key === "Enter" && (suche = eingabe)}
            aria-label="Vorlagen durchsuchen"
          />
        </div>
        <div class="liste raster-liste">
          {#if vorlagen.length === 0}
            <p class="muted leer">Keine Vorlagen gefunden.</p>
          {:else}
            <VirtuellesRaster
              eintraege={vorlagen}
              schluessel={vorlagenSchluessel}
              minBreite={KACHEL_MIN_PX}
              zusatzHoehe={KACHEL_ZUSATZ_PX}
            >
              {#snippet kachel(v: VorlageInfo)}
                {@const drin = spiel.enthaelt(v)}
                <button
                  class="kachel"
                  class:gewaehlt={drin}
                  onclick={() => umschalten(v)}
                  disabled={exportLaeuft}
                  title={drin ? `${v.name} – Klick entfernt das Zeichen` : `${v.name} – Klick wählt das Zeichen`}
                >
                  <Miniatur vorlage={v} px={MINIATUR_PX} />
                  <span class="name">{v.name}</span>
                  {#if drin}<span class="haken" aria-hidden="true">✓</span>{/if}
                </button>
              {/snippet}
            </VirtuellesRaster>
          {/if}
        </div>
      </section>

      <section class="spalte auswahl" class:sichtbar={bereich === "auswahl"} data-tour="spiel-auswahl">
        <div class="leiste">
          <strong>Auswahl</strong>
          <span class="muted">{spiel.auswahl.length}</span>
          <span class="spacer"></span>
          <span class="knoepfe" data-tour="spiel-zufall">
            <button
              onclick={() => (zufallOffen = true)}
              disabled={exportLaeuft || !store.katalog}
              title="Zeichen zufällig aus ausgewählten Ordnern wählen"
            >
              Zufällig…
            </button>
            <button
              onclick={() => spiel.mischen()}
              disabled={spiel.auswahl.length < 2 || exportLaeuft}
              title="Reihenfolge zufällig mischen (bestimmt die Plätze auf den Bögen)"
            >
              Mischen
            </button>
            <button onclick={auswahlLeeren} disabled={spiel.auswahl.length === 0 || exportLaeuft}>Leeren</button>
          </span>
        </div>
        <div class="leiste sets" data-tour="spiel-sets">
          <select
            aria-label="Gespeichertes Zeichen-Set laden"
            value={setId ?? ""}
            onchange={(e) => {
              if (e.currentTarget.value === PROJEKT_WAHL) {
                e.currentTarget.value = "";
                setId = null;
                void projektUebernehmen();
                return;
              }
              const id = Number(e.currentTarget.value);
              setId = id || null;
              setMeldung = null;
              if (id) void setUebernehmen(id);
            }}
            disabled={exportLaeuft}
          >
            <option value="">
              {sets.length > 0 || projektAnzahl > 0 ? "Set laden …" : "Keine gespeicherten Sets"}
            </option>
            {#if projektAnzahl > 0}
              <option value={PROJEKT_WAHL}>Offenes Projekt ({projektAnzahl})</option>
            {/if}
            {#each sets as x (x.id)}<option value={x.id}>{x.name} ({x.anzahl})</option>{/each}
          </select>
          <button
            onclick={() => (setSpeichernOffen = !setSpeichernOffen)}
            disabled={spiel.auswahl.length === 0 || exportLaeuft}
            title="Aktuelle Auswahl unter einem Namen speichern"
          >
            Als Set speichern…
          </button>
          <button
            class="ghost"
            onclick={() => (setsVerwaltenOffen = true)}
            disabled={exportLaeuft}
            title="Sets importieren, exportieren, umbenennen oder löschen"
          >
            Sets verwalten…
          </button>
        </div>
        {#if setSpeichernOffen}
          <form class="leiste sets" onsubmit={setSpeichern}>
            <input bind:value={setName} maxlength="60" placeholder="Name des Sets, z. B. Grundausbildung" aria-label="Name des Sets" />
            <button class="primary" type="submit" disabled={setName.trim() === ""}>Speichern</button>
          </form>
        {/if}
        {#if setMeldung}<div class="hinweis set-meldung">{setMeldung}</div>{/if}
        {#if doppelt.size > 0}
          <div class="hinweis doppelt-hinweis">
            {doppelt.size} Zeichen haben denselben Namen (rot markiert) und sind auf den Karten nicht zu unterscheiden.
            Bitte umbenennen.
          </div>
        {/if}
        {#if onlineMemory}
          <div class="leiste sets" data-tour="spiel-paarbilder">
            <span class="muted">{mitBild} von {spiel.auswahl.length} mit Bild, sonst steht der Name auf der Karte</span>
            <span class="spacer"></span>
            <button class="ghost" onclick={() => (bilderOffen = true)} title="Alle dauerhaft hinterlegten Bilder ansehen und entfernen">
              Bilder verwalten…
            </button>
          </div>
        {/if}
        <div class="liste" bind:this={auswahlListe}>
          {#if spiel.auswahl.length === 0}
            <p class="muted leer">Wähle links die Zeichen aus. Der Name auf der Karte lässt sich hier korrigieren.</p>
          {:else}
            {#each spiel.auswahl as z, i (vorlagenSchluessel(z.info))}
              <div class="eintrag" class:gezogen={ziehIndex === i}>
                <button
                  class="ghost icon griff"
                  onpointerdown={(e) => ziehStart(e, i)}
                  onpointermove={ziehBewegen}
                  onpointerup={ziehEnde}
                  onpointercancel={ziehEnde}
                  onkeydown={(e) => tasteZeile(e, i)}
                  disabled={exportLaeuft}
                  title="Ziehen zum Verschieben (oder Alt + Pfeil hoch/runter)"
                  aria-label="{z.info.name} verschieben"
                >
                  ⠿
                </button>
                <span class="nr muted">{i + 1}</span>
                <span class="mini-klein"><Miniatur vorlage={z.info} px={AUSWAHL_MINIATUR_PX} /></span>
                <input
                  type="text"
                  class:doppelt={doppelt.has(i)}
                  bind:value={z.name}
                  placeholder={vorschau?.namen[i] ?? z.info.name}
                  title="Name auf der Karte (leer = Dateiname)"
                  aria-label="Name auf der Karte für {z.info.name}"
                  disabled={exportLaeuft}
                  onkeydown={(e) => tasteZeile(e, i)}
                />
                {#if onlineMemory}
                  {@const bild = paarbilder.fuer(z.info)}
                  <button
                    class="paarbild"
                    class:leer={!bild}
                    onclick={() => (bildFuer = z)}
                    disabled={onlineLaeuft}
                    title={bild ? "Hinterlegtes Bild ändern oder entfernen" : "Bild statt des Namens hinterlegen"}
                    aria-label="Bild zu {z.info.name} {bild ? 'ändern' : 'hinterlegen'}"
                  >
                    {#if bild}<img src={paarbildAdresse(bild)} alt="" />{:else}＋ Bild{/if}
                  </button>
                {/if}
                <span class="pfeile">
                  <button
                    class="ghost icon"
                    onclick={() => spiel.verschieben(i, i - 1)}
                    disabled={i === 0 || exportLaeuft}
                    aria-label="{z.info.name} nach oben"
                  >
                    ▲
                  </button>
                  <button
                    class="ghost icon"
                    onclick={() => spiel.verschieben(i, i + 1)}
                    disabled={i === spiel.auswahl.length - 1 || exportLaeuft}
                    aria-label="{z.info.name} nach unten"
                  >
                    ▼
                  </button>
                </span>
                <button class="ghost icon" onclick={() => spiel.entfernen(z.info)} disabled={exportLaeuft} aria-label="{z.info.name} entfernen">✕</button>
              </div>
            {/each}
          {/if}
        </div>
      </section>

      {#if !online}
        <section class="spalte vorschau" class:sichtbar={bereich === "vorschau"} data-tour="spiel-vorschau">
          <div class="leiste">
            <button onclick={() => (seite = Math.max(0, seite - 1))} disabled={seite <= 0} aria-label="Vorherige Seite">‹</button>
            <span class="seitenname">{aktuelleSeite || "Vorschau"}</span>
            <button onclick={() => (seite = Math.min(seitenAnzahl - 1, seite + 1))} disabled={seite >= seitenAnzahl - 1} aria-label="Nächste Seite">›</button>
            <span class="muted">{seitenAnzahl > 0 ? `Seite ${seite + 1} von ${seitenAnzahl}` : ""}</span>
          </div>
          <div class="liste bild">
            {#if vorschauFehler}
              <div class="hinweis fehler">{vorschauFehler}</div>
            {:else if vorschau}
              <button class="bildknopf" onclick={vergroessern} title="Klick vergrößert die Seite" class:aktualisiert={laedt}>
                <img src={vorschau.bild} alt="Vorschau: {aktuelleSeite}" />
              </button>
              <p class="muted klein">
                {#if spiel.art === "bingo"}
                  {store.config.spiel.bingo_karten} Spielerkarten mit {vorschau.spalten} × {vorschau.zeilen} Feldern ·
                {:else}
                  {vorschau.spalten} × {vorschau.zeilen} = {vorschau.pro_seite} Zeichen pro Seite ·
                {/if}
                {vorschau.seiten.length} Seite(n) · Klick auf die Seite vergrößert sie
              </p>
              {#each vorschau.hinweise as h, i (i)}
                <div class="hinweis">{#if h.position > 0}#{h.position} {h.zeichen}: {/if}{h.hinweis.text}</div>
              {/each}
            {:else}
              <p class="muted leer">Sobald Zeichen gewählt sind, erscheint hier die Vorschau der Druckbögen.</p>
            {/if}
          </div>
        </section>
      {/if}
    </div>

    <footer bind:this={fussLeiste}>
      {#if !istWeb}
        <div class="ziel">
          <span class="muted">Ziel:</span>
          <code title={store.ausgabeOrdner}>{store.ausgabeOrdner}</code>
          <button onclick={zielWaehlen} disabled={exportLaeuft}>Ändern…</button>
        </div>
      {/if}
      {#if exportLaeuft}
        <div class="fortschritt">
          <progress max={fortschritt?.gesamt ?? 1} value={fortschritt?.fertig ?? 0}></progress>
          <span class="muted">{fortschritt?.schritt ?? "Starte …"}</span>
        </div>
        <button onclick={() => api.exportAbbrechen()}>Abbrechen</button>
      {/if}
      {#if exportFehler}<div class="hinweis fehler">{exportFehler}</div>{/if}
      {#if bericht}
        <div class="ergebnis">
          <strong>Fertig:</strong> {bericht.anzahl_seiten} Seiten in {(bericht.dauer_ms / 1000).toFixed(1)} s
          <button onclick={() => exportOeffnen(bericht!.dateien[0])}>{istWeb ? "PDF herunterladen" : "PDF öffnen"}</button>
          <button onclick={() => exportOeffnen(bericht!.ordner)}>{istWeb ? "Alles als ZIP" : "Ordner öffnen"}</button>
          {#if bericht.session_datei}
            <span class="muted">Sitzungsdatei gespeichert: {bericht.session_datei.split(/[\\/]/).pop()}</span>
          {/if}
        </div>
      {/if}
      <span class="spacer"></span>
      {#if onlineSchiffe}
        <span class="online" data-tour="spiel-online-schiffe" title="Schiffe versenken online: zwei Teams am Handy, eine Spielleitung">
          <input
            class="online-bezeichnung"
            type="text"
            maxlength={MAX_BEZEICHNUNG}
            placeholder="Bezeichnung (optional)"
            title="Erscheint in der Übersicht der Spielsitzungen, z. B. „Ausbildungsabend 12.01.“"
            aria-label="Bezeichnung der Spielsitzung"
            bind:value={onlineBezeichnung}
            disabled={onlineLaeuft}
          />
          <label
            class="anzahl"
            title="Mit so vielen Treffern gewinnt ein Team die Runde (in der Spielleitung änderbar)"
            data-tour="spiel-schiffe-ziel"
          >
            <span>Treffer zum Sieg</span>
            <input type="number" min="1" max={Math.floor(schiffeFelder / 2)} step="1" bind:value={schiffeZiel} disabled={onlineLaeuft} />
          </label>
          {#if spiel.anzahl < schiffeVorschlag}
            <button
              onclick={schiffeVorschlagUebernehmen}
              disabled={onlineLaeuft}
              title="Doppelt so viele Zeichen wie Felder: mehrere Runden hintereinander mit neu gemischten Zeichen"
            >
              {schiffeVorschlag} Zeichen für mehrere Runden
            </button>
          {/if}
          <button
            class="primary"
            onclick={onlineStarten}
            disabled={exportLaeuft || onlineLaeuft || spiel.auswahl.length === 0}
            data-tour="spiel-schiffe-start"
          >
            Online spielen…
          </button>
          <button
            onclick={() => (sitzungenOffen = true)}
            title="Alle Spielsitzungen anzeigen, öffnen und löschen"
            data-tour="spiel-sitzungen"
          >
            Sitzungen…
          </button>
        </span>
      {/if}
      {#if onlineMemory}
        <span class="online" data-tour="spiel-online-memory" title="Memory am Handy: ein gemeinsames Feld, alle decken reihum auf">
          <input
            class="online-bezeichnung"
            type="text"
            maxlength={MAX_BEZEICHNUNG}
            placeholder="Bezeichnung (optional)"
            title="Erscheint in der Übersicht der Spielsitzungen, z. B. „Ausbildungsabend 12.01.“"
            aria-label="Bezeichnung der Spielsitzung"
            bind:value={onlineBezeichnung}
            disabled={onlineLaeuft}
          />
          <select bind:value={memoryModus} aria-label="Spielweise für Online-Memory" disabled={onlineLaeuft}>
            {#each memory.MODI as m (m.id)}<option value={m.id} title={m.text}>{m.label}</option>{/each}
          </select>
          <button
            class="primary"
            onclick={onlineStarten}
            disabled={exportLaeuft || onlineLaeuft || spiel.auswahl.length === 0}
            data-tour="spiel-memory-start"
          >
            Online spielen…
          </button>
          <button
            onclick={() => (sitzungenOffen = true)}
            title="Alle Spielsitzungen anzeigen, öffnen und löschen"
            data-tour="spiel-sitzungen"
          >
            Sitzungen…
          </button>
        </span>
      {/if}
      {#if onlineBingo}
        <span class="online" data-tour="spiel-online" title="Bingo am Handy: ein Link für alle, Karten nach Bestätigung der Spielleitung">
          <input
            class="online-bezeichnung"
            type="text"
            maxlength={MAX_BEZEICHNUNG}
            placeholder="Bezeichnung (optional)"
            title="Erscheint in der Übersicht der Spielsitzungen, z. B. „Ausbildungsabend 12.01.“"
            aria-label="Bezeichnung der Spielsitzung"
            bind:value={onlineBezeichnung}
            disabled={onlineLaeuft}
          />
          <select bind:value={onlineModus} aria-label="Modus für Online-Bingo" disabled={onlineLaeuft} data-tour="spiel-online-modus">
            {#each BINGO_MODI as m (m.id)}<option value={m.id} title={m.text}>{m.label}</option>{/each}
          </select>
          <button
            class="primary"
            onclick={onlineStarten}
            disabled={exportLaeuft || onlineLaeuft || spiel.auswahl.length === 0}
            data-tour="spiel-online-start"
          >
            Online spielen…
          </button>
          <button
            onclick={() => (sitzungenOffen = true)}
            title="Alle Spielsitzungen anzeigen, öffnen und löschen"
            data-tour="spiel-sitzungen"
          >
            Sitzungen…
          </button>
        </span>
      {/if}
      {#if !alsSeite}<button onclick={zu} disabled={exportLaeuft}>Schließen</button>{/if}
      {#if !online}
        <button
          class="primary"
          onclick={drucken}
          disabled={exportLaeuft || spiel.auswahl.length === 0}
          data-tour="spiel-drucken"
        >
          Drucken (PDF erstellen)
        </button>
      {/if}
    </footer>
  </div>
</div>

{#if zufallOffen}
  <ZufallDialog schliessen={() => (zufallOffen = false)} />
{/if}

{#if setsVerwaltenOffen}
  <ZeichenSetsVerwalten schliessen={() => (setsVerwaltenOffen = false)} geaendert={setsGeaendert} />
{/if}
{#if bildFuer}
  <PaarbildDialog
    info={bildFuer.info}
    name={bildFuer.name.trim() || bildFuer.info.name.replace(/_/g, " ")}
    schliessen={() => (bildFuer = null)}
  />
{/if}
{#if bilderOffen}
  <PaarbilderVerwalten schliessen={() => (bilderOffen = false)} />
{/if}
{#if sitzungenOffen}
  <BingoSitzungen schliessen={() => (sitzungenOffen = false)} />
{/if}

{#if gross}
  <div class="gross" role="presentation" onclick={(e) => e.target === e.currentTarget && (gross = false)}>
    <div class="gross-leiste">
      <strong>{aktuelleSeite}</strong>
      <span class="muted">Klick auf die Seite wechselt zwischen „Einpassen“ und „Originalgröße“ · Esc schließt</span>
      <span class="spacer"></span>
      <button onclick={() => (gross = false)}>Schließen</button>
    </div>
    <div class="gross-bild" class:voll={grossVoll}>
      {#if grossBild}
        <button class="bildknopf" onclick={() => (grossVoll = !grossVoll)} aria-label="Zoom wechseln">
          <img src={grossBild} alt="Vergrößerte Seite: {aktuelleSeite}" class:voll={grossVoll} />
        </button>
      {:else}
        <span class="muted">Lade …</span>
      {/if}
    </div>
  </div>
{/if}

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
    width: min(1280px, calc(100vw - 32px));
    height: calc(100vh - 48px);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  header,
  footer,
  .kopf {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    flex-wrap: wrap;
  }
  /* Langer Spielname bricht um, ? und ✕ bleiben rechts daneben */
  header {
    border-bottom: 1px solid var(--border);
    flex-wrap: nowrap;
  }
  footer {
    border-top: 1px solid var(--border);
  }
  .kopf {
    border-bottom: 1px solid var(--border);
    background: var(--panel-2);
  }
  h3 {
    margin: 0;
    font-size: 16px;
    flex: 1;
    min-width: 0;
  }
  .beschreibung {
    flex: 1;
    min-width: 260px;
    font-size: 13px;
  }
  .anzahl {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .anzahl input {
    width: 72px;
  }
  .status {
    font-size: 13px;
    font-weight: 600;
    color: var(--ok);
  }
  .status.warn {
    color: var(--warn);
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(260px, 1fr) minmax(260px, 340px) minmax(300px, 1fr);
    gap: 1px;
    background: var(--border);
  }
  .inhalt.ohne-vorschau {
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
  }
  .spalte {
    background: var(--panel);
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .leiste {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
  }
  .knoepfe {
    display: flex;
    gap: 6px;
  }
  .auswahl .leiste {
    flex-wrap: wrap;
    row-gap: 6px;
  }
  .leiste select {
    flex: 1;
    min-width: 0;
  }
  .leiste input[type="text"] {
    width: 130px;
  }
  .liste {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px;
  }
  .leer {
    padding: 8px;
  }
  .klein {
    font-size: 12px;
    margin: 6px 0;
  }
  .raster-liste {
    padding: 0;
    overflow: hidden;
  }
  .raster-liste .leer {
    padding: 16px;
  }
  .kachel {
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px;
    background: var(--panel-2);
    white-space: normal;
  }
  .kachel.gewaehlt {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
    background: var(--accent-soft);
  }
  .name {
    font-size: 12px;
    line-height: 1.25;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    word-break: break-word;
  }
  .haken {
    position: absolute;
    top: 6px;
    right: 6px;
    background: var(--accent);
    color: var(--accent-text);
    border-radius: 50%;
    width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    font-size: 12px;
  }
  .eintrag {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
  }
  .eintrag input {
    flex: 1;
    min-width: 0;
  }
  .eintrag.gezogen {
    opacity: 0.6;
  }
  .griff {
    cursor: grab;
    touch-action: none;
    padding: 2px 3px;
  }
  .eintrag.gezogen .griff {
    cursor: grabbing;
  }
  .pfeile {
    display: flex;
    flex-direction: column;
  }
  .pfeile button {
    font-size: 9px;
    line-height: 1;
    padding: 1px 4px;
  }
  .paarbild {
    flex: none;
    width: 64px;
    height: 40px;
    padding: 2px;
    font-size: 12px;
    background: #fff;
  }
  .paarbild.leer {
    background: none;
    border-style: dashed;
  }
  .paarbild img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .mini-klein {
    flex: none;
    width: 36px;
  }
  .nr {
    width: 22px;
    text-align: right;
    font-size: 12px;
  }
  .seitenname {
    font-weight: 600;
    flex: 1;
    text-align: center;
  }
  .bild {
    text-align: center;
  }
  .bildknopf {
    border: 1px solid var(--border);
    background: #fff;
    padding: 0;
    cursor: zoom-in;
    max-width: 100%;
  }
  .bildknopf img {
    display: block;
    max-width: 100%;
    height: auto;
  }
  .bildknopf.aktualisiert {
    opacity: 0.6;
  }
  .ziel {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    flex: 1 1 280px;
  }
  code {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
  }
  .fortschritt {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 160px;
  }
  progress {
    width: 100%;
  }
  .ergebnis {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    color: var(--ok);
  }
  .gross {
    position: fixed;
    inset: 0;
    z-index: 25;
    background: rgba(10, 16, 24, 0.82);
    display: flex;
    flex-direction: column;
    padding: 12px;
    gap: 8px;
  }
  .gross-leiste {
    display: flex;
    align-items: center;
    gap: 12px;
    color: #fff;
  }
  .gross-leiste button {
    color: var(--text);
  }
  .gross-leiste .muted {
    color: #c5cdd8;
  }
  .gross-bild {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .gross-bild.voll {
    overflow: auto;
    place-items: start center;
  }
  .gross-bild .bildknopf {
    max-height: 100%;
    cursor: zoom-in;
  }
  .gross-bild.voll .bildknopf {
    max-height: none;
  }
  .gross-bild img {
    max-height: calc(100vh - 80px);
    max-width: calc(100vw - 24px);
    width: auto;
    height: auto;
  }
  .gross-bild img.voll {
    max-height: none;
    max-width: none;
    cursor: zoom-out;
  }
  .reiter {
    display: none;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
  }
  .reiter button {
    padding: 8px 4px;
  }
  .reiter button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  .anzahl input[type="checkbox"] {
    width: auto;
  }
  .sets {
    flex-wrap: wrap;
  }
  .sets select,
  .sets input {
    flex: 1 1 160px;
    min-width: 0;
  }
  .set-meldung {
    margin: 6px 10px 0;
    white-space: normal;
  }
  /* Im Spiele-Server ist der Dialog die ganze Seite */
  .overlay.seite {
    position: static;
    inset: auto;
    background: none;
    display: block;
    height: 100%;
  }
  .dialog.seite {
    width: 100%;
    height: 100%;
    border-radius: 0;
    box-shadow: none;
  }
  @media (max-width: 760px) {
    .dialog {
      width: 100vw;
      height: 100dvh;
      max-height: 100dvh;
      border-radius: 0;
    }
    /* Je ein Bereich (Reiter), damit Listen und Knoepfe im sichtbaren Bereich bleiben */
    .reiter {
      display: grid;
    }
    .inhalt,
    .inhalt.ohne-vorschau {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 1fr);
    }
    .spalte {
      display: none;
    }
    .spalte.sichtbar {
      display: flex;
    }
    .beschreibung {
      min-width: 0;
      flex-basis: 100%;
    }
    /* Die ganze Seite scrollt statt eines schmalen Streifens zwischen Kopf und Fuss;
       Drucken & Co. bleiben unten stehen. */
    .overlay {
      display: block;
      overflow-y: auto;
    }
    .overlay.seite {
      height: auto;
      overflow: visible;
    }
    .dialog,
    .dialog.seite {
      height: auto;
      min-height: 100dvh;
      max-height: none;
    }
    .dialog.seite {
      min-height: 0;
    }
    .inhalt {
      flex: none;
      grid-template-rows: auto;
    }
    .liste {
      flex: none;
      overflow: visible;
    }
    /* Das virtuelle Raster scrollt selbst und braucht eine feste Hoehe */
    .raster-liste {
      height: 75dvh;
      overflow: hidden;
    }
    footer {
      position: sticky;
      bottom: 0;
      z-index: 2;
      background: var(--panel);
      padding: 8px 12px;
      gap: 8px;
    }
  }
  .online {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }
  .online-bezeichnung {
    width: 190px;
  }
  /* Telefon: Knoepfe mit Luft dazwischen statt dicht an dicht */
  @media (max-width: 760px) {
    .online {
      gap: 8px;
      flex-basis: 100%;
    }
    .online-bezeichnung {
      flex: 1 1 160px;
      width: auto;
      min-width: 0;
    }
    .online button {
      flex: 1 1 auto;
    }
  }
  input.doppelt {
    border-color: var(--danger);
    background: var(--danger-soft);
  }
  .doppelt-hinweis {
    margin: 6px 10px 0;
    font-size: 12px;
  }
</style>
