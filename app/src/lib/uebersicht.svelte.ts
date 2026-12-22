// Zustand der Uebersichtsblaetter fuer Sortierkoffer (Svelte 5 Runes).
//
// Der Stand (`u`) ist unveraenderlich: `aendern` arbeitet auf einer Kopie und legt den alten Stand
// in den Verlauf. Dadurch ist „Rückgängig“ immer genau der vorherige Stand.

import { api, fehlerText } from "./api";
import { store } from "./store.svelte";
import { beispieleAusKatalog } from "./tourBeispiele";
import type {
  DruckConfig,
  GrafikStatus,
  Kategorie,
  Koffer,
  Uebersicht,
  UebersichtInfo,
  UebersichtProjekt,
  UebersichtSession,
  UebersichtZeichen,
  VorlageInfo,
  Zelle,
} from "./types";
import {
  ausweichPlaetze,
  automatischeNummer,
  breiteVon,
  darstellungVon,
  dateinameText,
  einsatz,
  ersteLeere,
  fuelle,
  naechsteLeere,
  neueId,
  nummer,
  ortVon,
  passtInsRaster,
  RICHTUNGEN,
  schluessel,
  uebersichtAusDatei,
  ueberlappt,
  umfassend,
  verschiebe,
  weiter,
  zeichenAusVorlage,
  zelleBei,
  zellenVon,
  type Bereich,
  type Einsatz,
  type FuellOptionen,
  type Ort,
  type Richtung,
} from "./uebersicht";

/** Schritte, die „Rückgängig“ zuruecknehmen kann. */
const VERLAUF_MAX = 80;
const MELDUNG_MS = 5000;
/** So lange zeigt der orange Rahmen, wohin ein Zeichen gerueckt ist. */
const MARKIERUNG_MS = 5000;
const SPEICHER_MS = 500;
const SPEICHER_SCHLUESSEL = "tzdg-uebersicht";
const RICHTUNG_SCHLUESSEL = "tzdg-uebersicht-richtung";
/** Projekt mit Beispielzeichen in der Tour und Anzahl der davon platzierten. */
const BEISPIEL_NAME = "Beispielprojekt";
const BEISPIEL_PLATZIERT = 7;
const VORLAGEN_GRUPPE = "Aus den Vorlagen ergänzt";

/** Im Browser gemerkter Stand. */
interface Zwischenstand extends UebersichtSession {
  name: string;
  /** Der Stand ist auch als Datei oder auf dem Server gespeichert. */
  gesichert: boolean;
  serverStand: number;
}

function gemerkteRichtung(): Richtung {
  try {
    const wert = localStorage.getItem(RICHTUNG_SCHLUESSEL);
    return RICHTUNGEN.find((r) => r.id === wert)?.id ?? "unten";
  } catch {
    return "unten";
  }
}

interface Verlauf {
  stand: Uebersicht;
  koffer: number;
  auswahl: ReadonlySet<string>;
  text: string;
}

export interface UebersichtMeldung {
  text: string;
  /** Knopf „Rückgängig“ anbieten. */
  zurueck: boolean;
}

/** Zeichen mit seinem Projekt. */
export interface ZeichenEintrag {
  zeichen: UebersichtZeichen;
  projekt: UebersichtProjekt;
}

class UebersichtStore {
  /** Aktueller Stand; `null`, bis der Bereich zum ersten Mal geoeffnet wird. */
  u = $state.raw<Uebersicht | null>(null);
  /** Bereich ist offen (statt Startseite oder Projekt). */
  offen = $state(false);
  index = $state(0);
  auswahl = $state.raw<ReadonlySet<string>>(new Set());
  ansicht = $state<"blaetter" | "beschriftungen">("blaetter");
  /** Jeder Klick ergaenzt die Auswahl. */
  mehrfach = $state(false);
  /** Naechster Klick bestimmt das Ziel der Auswahl. */
  verschieben = $state(false);
  meldung = $state<UebersichtMeldung | null>(null);
  /** Zellen mit orangem Rahmen. */
  markiert = $state.raw<ReadonlySet<string>>(new Set());
  status = $state.raw<ReadonlyMap<string, GrafikStatus>>(new Map());
  /** Seit dem letzten Speichern oder Export veraendert? */
  geaendert = $state(false);
  /** Name, unter dem die Uebersicht gespeichert ist; leer = noch nie gespeichert. */
  name = $state("");
  /** Zeitpunkt der Datei auf dem Server beim Oeffnen oder Speichern (0 = unbekannt). */
  serverStand = 0;
  /** Wohin es nach dem Einsetzen weitergeht. */
  #richtung = $state<Richtung>(gemerkteRichtung());

  #zurueck = $state.raw<Verlauf[]>([]);
  #vor = $state.raw<Verlauf[]>([]);
  #schluessel = "";
  #meldungTimer: ReturnType<typeof setTimeout> | undefined;
  #markierTimer: ReturnType<typeof setTimeout> | undefined;
  #speicherTimer: ReturnType<typeof setTimeout> | undefined;
  #pruefLauf = 0;

  // Abgeleitete Werte -------------------------------------------------------------------------

  get richtung(): Richtung {
    return this.#richtung;
  }

  set richtung(r: Richtung) {
    this.#richtung = r;
    try {
      localStorage.setItem(RICHTUNG_SCHLUESSEL, r);
    } catch {
      // Speicher gesperrt: gilt dann nur bis zum Neuladen
    }
  }

  /** Vorgaben ohne Proxys, damit sie sich in den Stand kopieren lassen. */
  readonly #info = $derived($state.snapshot(store.info!.uebersicht) as UebersichtInfo);
  readonly #werk = $derived($state.snapshot(store.info!.werkseinstellungen) as DruckConfig);

  get info(): UebersichtInfo {
    return this.#info;
  }

  /** Werkseinstellungen zum Auffuellen aelterer Projektdateien. */
  get werk(): DruckConfig {
    return this.#werk;
  }

  get stand(): Uebersicht {
    return this.u!;
  }

  get koffer(): Koffer {
    return this.stand.koffer[this.index];
  }

  readonly #eintraege = $derived.by(() => {
    const m = new Map<string, ZeichenEintrag>();
    for (const projekt of this.u?.projekte ?? [])
      for (const zeichen of projekt.zeichen) m.set(zeichen.id, { zeichen, projekt });
    return m;
  });

  /** Alle Zeichen in Reihenfolge der Projekte. */
  get eintraege(): ReadonlyMap<string, ZeichenEintrag> {
    return this.#eintraege;
  }

  readonly #vorkommen = $derived.by(() => {
    const m = new Map<string, { anzahl: number; koffer: number[] }>();
    this.u?.koffer.forEach((k, i) => {
      for (const z of k.zellen) {
        if (!z.zeichen) continue;
        const v = m.get(z.zeichen) ?? { anzahl: 0, koffer: [] };
        v.anzahl++;
        if (!v.koffer.includes(i + 1)) v.koffer.push(i + 1);
        m.set(z.zeichen, v);
      }
    });
    return m;
  });

  /** Wie oft und in welchen Koffern (ab 1) ein Zeichen liegt. */
  vorkommen(id: string): { anzahl: number; koffer: number[] } {
    return this.#vorkommen.get(id) ?? { anzahl: 0, koffer: [] };
  }

  platziert(id: string): boolean {
    return this.#vorkommen.has(id);
  }

  fehlt(id: string | null): boolean {
    return !!id && !!this.status.get(id)?.fehlt;
  }

  /** Zeichen auf den Blaettern, deren Grafik fehlt. */
  get fehlendAufBlatt(): string[] {
    return [...this.#eintraege.values()]
      .filter((e) => this.platziert(e.zeichen.id) && this.fehlt(e.zeichen.id))
      .map((e) => e.zeichen.name);
  }

  get offeneZeichen(): UebersichtZeichen[] {
    return [...this.#eintraege.values()].map((e) => e.zeichen).filter((z) => !this.platziert(z.id) && !z.ausgeblendet);
  }

  /** Platzierte Zeichen sind immer sichtbar. */
  ausgeblendet(z: UebersichtZeichen): boolean {
    return !!z.ausgeblendet && !this.platziert(z.id);
  }

  /** Belegte Zellen der Auswahl. */
  readonly #gewaehlt = $derived.by(() => {
    const k = this.u?.koffer[this.index];
    return k ? k.zellen.filter((z) => zellenVon(z).some((s) => this.auswahl.has(s))) : [];
  });
  get gewaehlt(): Zelle[] {
    return this.#gewaehlt;
  }

  get auswahlBereich(): Bereich | null {
    return umfassend(this.auswahl);
  }

  /** Eine leere Zelle oder ein belegtes Feld ist gewaehlt: Dorthin kommt „Einsetzen“. */
  get ziel(): Ort | null {
    const erste = [...this.auswahl][0];
    return erste ? ortVon(erste) : null;
  }

  /** Breite eines Zeichens in Zellen (S1: 2). */
  breite(id: string | null): number {
    const e = id ? this.#eintraege.get(id) : undefined;
    return e ? breiteVon(e.projekt.config.layout) : 1;
  }

  nameVon(z: Zelle): string {
    return (z.zeichen && this.#eintraege.get(z.zeichen)?.zeichen.name) || "Freier Text";
  }

  nummer(i: number): string {
    return nummer(this.stand, i);
  }

  automatischeNummer(i: number): string {
    return automatischeNummer(this.stand, i);
  }

  get verbindbar(): boolean {
    const b = this.auswahlBereich;
    if (!b || b.zeilen * b.spalten < 2) return false;
    const [z] = this.#gewaehlt;
    return !(this.#gewaehlt.length === 1 && z.zeilen === b.zeilen && z.spalten === b.spalten);
  }

  /** Verbundene Zelle, die groesser ist als ihr Inhalt braucht. */
  #istVerbunden(z: Zelle): boolean {
    return z.zeilen > 1 || z.spalten > this.breite(z.zeichen);
  }

  get trennbar(): boolean {
    return this.#gewaehlt.some((z) => this.#istVerbunden(z));
  }

  get rueckgaengigText(): string | null {
    return letzter(this.#zurueck)?.text ?? null;
  }

  get wiederholenText(): string | null {
    return letzter(this.#vor)?.text ?? null;
  }

  get leer(): boolean {
    const u = this.u;
    return !u || (u.projekte.length === 0 && u.koffer.every((k) => k.zellen.length === 0 && !k.ueberschrift));
  }

  // Oeffnen, Speichern ------------------------------------------------------------------------

  /** Holt beim ersten Mal den letzten Stand dieses Geraets. */
  bereiten(): void {
    if (this.u) return;
    const letzter = this.#ausBrowser();
    this.#setze(letzter?.uebersicht ?? structuredClone(this.info.standard), letzter?.name, letzter?.serverStand);
    this.geaendert = !this.leer && !letzter?.gesichert;
  }

  /** Oeffnet den Bereich mit dem aktuellen Stand. */
  oeffnen(): void {
    this.bereiten();
    void this.pruefen();
    this.offen = true;
  }

  /** Fragt nach, wenn ungespeicherte Aenderungen verloren gingen. */
  async darfErsetzen(titel: string): Promise<boolean> {
    if (!this.geaendert || this.leer) return true;
    return store.bestaetigen(
      titel,
      "Die aktuelle Übersicht wird ersetzt. Nicht gespeicherte Änderungen gehen verloren.",
      "Weiter",
    );
  }

  /** `stand` liegt jetzt unter `name`; wurde inzwischen weitergearbeitet, bleibt er ungespeichert. */
  gesichert(stand: Uebersicht, name: string, serverStand = 0): void {
    this.name = name;
    this.serverStand = serverStand;
    if (this.stand === stand) this.geaendert = false;
    this.#merken();
  }

  /**
   * Zeigt fuer die Tour ein Blatt mit Beispielzeichen, wenn noch nichts darauf ist. Liefert eine
   * Funktion, die den eigenen Stand wiederherstellt.
   */
  beispielZeigen(katalog: Kategorie | null): () => void {
    this.bereiten();
    const [eigener, name, serverStand] = [this.stand, this.name, this.serverStand];
    const [geaendert, ansicht] = [this.geaendert, this.ansicht];
    this.ansicht = "blaetter";
    if (!this.leer) return () => (this.ansicht = ansicht);
    const zeichen = beispieleAusKatalog(katalog).map((v) => zeichenAusVorlage(v, BEISPIEL_NAME));
    if (zeichen.length === 0) return () => (this.ansicht = ansicht);
    const u = structuredClone(this.info.standard);
    u.projekte = [{ id: neueId(), name: BEISPIEL_NAME, herkunft: "projekt", config: this.werk, zeichen }];
    const k = u.koffer[0];
    k.ueberschrift = "Beispielkoffer";
    k.zellen = zeichen
      .slice(0, BEISPIEL_PLATZIERT)
      .map((z, i) =>
        this.neueZelle({ zeile: k.zeilen - 1 - (i % k.zeilen), spalte: Math.floor(i / k.zeilen), zeilen: 1, spalten: 1 }, z.id),
      );
    this.#setze(u);
    return () => {
      this.#setze(eigener, name, serverStand);
      this.geaendert = geaendert;
      this.ansicht = ansicht;
    };
  }

  neu(): void {
    this.#setze(structuredClone(this.info.standard));
    this.#merken();
  }

  /** Laedt eine Uebersichtsdatei; wirft bei einer falschen Datei. */
  laden(daten: unknown, name: string, serverStand = 0): void {
    this.#setze(uebersichtAusDatei(daten, this.info, this.werk), name, serverStand);
    this.#merken();
  }

  /** Dateiname ohne Endung. */
  nameAusDatei(datei: string): string {
    const endung = this.info.session_endung;
    return datei.endsWith(endung) ? datei.slice(0, -endung.length) : datei.replace(/\.json$/i, "");
  }

  session(): UebersichtSession {
    return { format: this.info.session_format, version: this.info.session_version, uebersicht: this.stand };
  }

  #setze(u: Uebersicht, name = "", serverStand = 0): void {
    this.u = u;
    this.name = name;
    this.serverStand = serverStand;
    this.index = 0;
    this.#zurueck = [];
    this.#vor = [];
    this.geaendert = false;
    this.ansicht = "blaetter";
    this.auswaehlen([]);
    void this.pruefen();
  }

  /** Stand im Browser merken, damit ein Neuladen (z. B. am Telefon) keine Arbeit kostet. */
  #merken(): void {
    clearTimeout(this.#speicherTimer);
    this.#speicherTimer = setTimeout(() => {
      try {
        localStorage.setItem(SPEICHER_SCHLUESSEL, JSON.stringify(this.#zwischenstand()));
      } catch {
        // voller oder gesperrter Speicher: lieber kein Zwischenstand als ein veralteter
        try {
          localStorage.removeItem(SPEICHER_SCHLUESSEL);
        } catch {
          // Speicher gesperrt
        }
      }
    }, SPEICHER_MS);
  }

  #zwischenstand(): Zwischenstand {
    return { ...this.session(), name: this.name, gesichert: !this.geaendert, serverStand: this.serverStand };
  }

  #ausBrowser(): { uebersicht: Uebersicht; name: string; gesichert: boolean; serverStand: number } | null {
    try {
      const text = localStorage.getItem(SPEICHER_SCHLUESSEL);
      if (!text) return null;
      const daten = JSON.parse(text) as Partial<Zwischenstand>;
      return {
        uebersicht: uebersichtAusDatei(daten, this.info, this.werk),
        name: typeof daten.name === "string" ? daten.name : "",
        gesichert: daten.gesichert === true,
        serverStand: typeof daten.serverStand === "number" ? daten.serverStand : 0,
      };
    } catch {
      return null;
    }
  }

  /** Sucht die Grafiken aller Zeichen (nach dem Oeffnen und nach neuen Projekten). */
  async pruefen(): Promise<void> {
    const lauf = ++this.#pruefLauf;
    const u = this.stand;
    try {
      // Logo und Koffer braucht die Suche nicht
      const liste = await api.uebersichtPruefen({ ...u, logo: null, koffer: [] }, store.vorlagenOrdner);
      if (lauf === this.#pruefLauf) this.status = new Map(liste.map((s) => [s.id, s]));
    } catch (e) {
      if (lauf === this.#pruefLauf) this.melden(`Grafiken nicht geprüft: ${fehlerText(e)}`);
    }
  }

  // Aendern und Verlauf -----------------------------------------------------------------------

  /**
   * Aendert den Stand auf einer Kopie. `fn` liefert `false`, wenn nichts geaendert werden soll.
   * Aufeinanderfolgende Aenderungen mit gleichem `schluessel` (Tippen) sind ein Schritt.
   */
  aendern(text: string, fn: (u: Uebersicht) => boolean | void, schluesselNeu = ""): boolean {
    const alt = this.stand;
    // Projekte werden nur als Ganzes ersetzt, sie muessen nicht kopiert werden
    const neu: Uebersicht = {
      ...alt,
      projekte: [...alt.projekte],
      koffer: structuredClone(alt.koffer),
      beschriftung: { ...alt.beschriftung },
    };
    if (fn(neu) === false) return false;
    if (!schluesselNeu || schluesselNeu !== this.#schluessel)
      this.#zurueck = [...this.#zurueck.slice(1 - VERLAUF_MAX), { stand: alt, koffer: this.index, auswahl: this.auswahl, text }];
    this.#schluessel = schluesselNeu;
    this.#vor = [];
    // „Rückgängig“ in einer aelteren Meldung wuerde sonst den falschen Schritt zuruecknehmen
    this.meldung = null;
    this.#uebernehmen(neu);
    return true;
  }

  #uebernehmen(neu: Uebersicht): void {
    const projekteNeu = neu.projekte.some((p) => !this.u?.projekte.includes(p));
    this.u = neu;
    this.index = Math.min(this.index, neu.koffer.length - 1);
    this.geaendert = true;
    this.#auswahlPassend();
    this.#merken();
    if (projekteNeu) void this.pruefen();
  }

  /** Aendert den aktuellen Koffer. */
  aendernKoffer(text: string, fn: (k: Koffer) => boolean | void, schluesselNeu = ""): boolean {
    const i = this.index;
    return this.aendern(text, (u) => fn(u.koffer[i]), schluesselNeu && `${i}:${schluesselNeu}`);
  }

  rueckgaengig(): void {
    this.#springe("zurueck");
  }

  wiederholen(): void {
    this.#springe("vor");
  }

  #springe(richtung: "zurueck" | "vor"): void {
    const von = richtung === "zurueck" ? this.#zurueck : this.#vor;
    const schritt = letzter(von);
    if (!schritt) return;
    const hier: Verlauf = { stand: this.stand, koffer: this.index, auswahl: this.auswahl, text: schritt.text };
    if (richtung === "zurueck") {
      this.#zurueck = von.slice(0, -1);
      this.#vor = [...this.#vor, hier];
    } else {
      this.#vor = von.slice(0, -1);
      this.#zurueck = [...this.#zurueck, hier];
    }
    this.#schluessel = "";
    this.verschieben = false;
    this.index = schritt.koffer;
    this.auswahl = schritt.auswahl;
    this.#uebernehmen(schritt.stand);
    this.melden(`${richtung === "zurueck" ? "Rückgängig gemacht" : "Wiederholt"}: ${schritt.text}`);
  }

  melden(text: string, zurueck = false): void {
    this.meldung = { text, zurueck };
    clearTimeout(this.#meldungTimer);
    this.#meldungTimer = setTimeout(() => (this.meldung = null), MELDUNG_MS);
  }

  #markieren(zellen: string[]): void {
    this.markiert = new Set(zellen);
    clearTimeout(this.#markierTimer);
    this.#markierTimer = setTimeout(() => (this.markiert = new Set()), MARKIERUNG_MS);
  }

  // Auswahl -----------------------------------------------------------------------------------

  auswaehlen(zellen: Iterable<string>): void {
    this.auswahl = new Set(zellen);
  }

  /** Waehlt ein platziertes Zeichen auf seinem Blatt aus, bei erneutem Aufruf das naechste Vorkommen. */
  zeige(id: string): void {
    const orte = this.stand.koffer.flatMap((k, i) => k.zellen.filter((z) => z.zeichen === id).map((z) => ({ i, z })));
    if (orte.length === 0) return;
    const hier = orte.findIndex(({ i, z }) => i === this.index && zellenVon(z).some((s) => this.auswahl.has(s)));
    const { i, z } = orte[(hier + 1) % orte.length];
    this.ansicht = "blaetter";
    if (i !== this.index) this.kofferWaehlen(i);
    this.auswaehlen(zellenVon(z));
    this.#markieren(zellenVon(z));
  }

  /** Waehlt alle belegten Zellen des Blatts aus. */
  alleAuswaehlen(): void {
    this.auswaehlen(this.koffer.zellen.filter((z) => z.zeichen || z.text).flatMap(zellenVon));
  }

  /** Auswahl auf ganze Zellen des Rasters bringen (nach Rueckgaengig, neuem Raster …). */
  #auswahlPassend(): void {
    const k = this.koffer;
    const orte = [...this.auswahl].map(ortVon).filter(([z, s]) => z < k.zeilen && s < k.spalten);
    this.auswaehlen(orte.flatMap(([z, s]) => this.zellenAn(z, s)));
  }

  /** Schluessel der Zelle an einer Stelle (verbundene Zellen vollstaendig). */
  zellenAn(zeile: number, spalte: number): string[] {
    const z = zelleBei(this.koffer, zeile, spalte);
    return z ? zellenVon(z) : [schluessel(zeile, spalte)];
  }

  /** Alle Zellen in einem Rechteck, angeschnittene verbundene Zellen vollstaendig. */
  zellenIn(b: Bereich): string[] {
    return zellenVon(b).flatMap((s) => this.zellenAn(...ortVon(s)));
  }

  kofferWaehlen(i: number): void {
    this.index = i;
    this.mehrfach = false;
    this.verschieben = false;
    this.auswaehlen([]);
  }

  // Einsetzen, Verschieben, Entfernen -----------------------------------------------------------

  einsatz(id: string, zeile: number, spalte: number): Einsatz | null {
    const alt = zelleBei(this.koffer, zeile, spalte);
    return einsatz(this.koffer, this.breite(id), zeile, spalte, this.breite(alt?.zeichen ?? null));
  }

  neueZelle(b: Bereich, zeichen: string | null): Zelle {
    const { zeile, spalte, zeilen, spalten } = b;
    return { ...this.info.standard_zelle, zeile, spalte, zeilen, spalten, zeichen };
  }

  /** Zeigt die Zelle ihr Zeichen mit Dateiname? Liefert dann den Namen. */
  #dateiname(k: Koffer, z: Zelle): string | null {
    const e = z.zeichen ? this.#eintraege.get(z.zeichen) : undefined;
    return e && darstellungVon(k, z, e.projekt.config.layout) === "dateiname" ? dateinameText(e.zeichen) : null;
  }

  /** Neue Zelle mit Zeichen, bei der Darstellung „Dateiname“ gleich mit dem Namen als Text. */
  #zeichenZelle(k: Koffer, b: Bereich, id: string): Zelle {
    const z = this.neueZelle(b, id);
    return { ...z, text: this.#dateiname(k, z) ?? "" };
  }

  /**
   * Fuehrt `fn` aus und gleicht die Texte an: Wechselt eine Zelle auf „Dateiname“, bekommt sie den Namen
   * als Text; beim Wechsel zurueck verschwindet er, wenn er nicht geaendert wurde. Eigener Text bleibt,
   * ausser `ersetzen` ist gesetzt.
   */
  #mitDateinamen(k: Koffer, fn: () => void, ersetzen = false): void {
    const vorher = new Map(k.zellen.map((z) => [z, this.#dateiname(k, z)]));
    fn();
    for (const [z, alt] of vorher) {
      const neu = this.#dateiname(k, z);
      if (neu === alt) continue;
      if (z.text === alt) z.text = neu ?? "";
      else if (neu && (!z.text || (ersetzen && !alt))) z.text = neu;
    }
  }

  /** Setzt Zeichen in die gewaehlte Zelle ein, ohne Auswahl in die erste freie. */
  async einsetzenAmZiel(ids: string[]): Promise<void> {
    const ort = this.ziel ?? ersteLeere(this.koffer, this.richtung);
    if (ort) await this.einsetzen(ids, ...ort);
    else this.melden("Auf diesem Blatt ist keine Zelle mehr frei.");
  }

  /**
   * Setzt Zeichen ab einer Zelle ein, weitere der Reihe nach in die naechsten freien Zellen.
   * Danach ist die naechste freie Zelle ausgewaehlt, so geht es ohne Klick auf das Blatt weiter.
   * Fragt nach, wenn ein S1-Schild einen Nachbarn verdraengen wuerde.
   */
  async einsetzen(ids: string[], zeile: number, spalte: number): Promise<void> {
    const richtung = this.richtung;
    const e = this.einsatz(ids[0], zeile, spalte);
    if (!e) return this.melden("Ein S1-Schild braucht zwei Zellen nebeneinander.");
    if (e.ersetzt && !e.ersetzt.zeichen && e.ersetzt.text)
      return this.melden("Dort steht freier Text. Bitte entferne ihn zuerst.");
    let ausweichen: (Ort | null)[] = [];
    if (e.nachbarn.length > 0) {
      const antwort = await this.#nachbarnFragen(ids[0], e);
      if (!antwort) return;
      if (antwort === "verschieben") ausweichen = ausweichPlaetze(this.koffer, e);
    }

    let anzahl = 0;
    let letzte: Bereich = e.bereich;
    const vorher = this.vorkommen(ids[0]).anzahl;
    this.aendernKoffer(ids.length === 1 ? "Zeichen eingesetzt" : `${ids.length} Zeichen eingesetzt`, (k) => {
      const finde = (z: Zelle) => zelleBei(k, z.zeile, z.spalte)!;
      if (e.inVerbund) this.#mitDateinamen(k, () => (finde(e.ersetzt!).zeichen = ids[0]));
      else {
        // Zuerst nachschlagen, dann verschieben: Danach stimmen die alten Stellen nicht mehr
        const nachbarn = e.nachbarn.map(finde);
        const weg = [...(e.ersetzt ? [finde(e.ersetzt)] : []), ...nachbarn.filter((_, i) => !ausweichen[i])];
        nachbarn.forEach((n, i) => {
          const ort = ausweichen[i];
          if (ort) [n.zeile, n.spalte] = ort;
        });
        k.zellen = [...k.zellen.filter((z) => !weg.includes(z)), this.#zeichenZelle(k, e.bereich, ids[0])];
      }
      anzahl = 1;
      for (const id of ids.slice(1)) {
        const ort = weiter(k, letzte, richtung, this.breite(id));
        if (!ort) break;
        letzte = { zeile: ort[0], spalte: ort[1], zeilen: 1, spalten: this.breite(id) };
        k.zellen.push(this.#zeichenZelle(k, letzte, id));
        anzahl++;
      }
    });
    // Gleich zur naechsten freien Zelle. Ein ersetztes Zeichen bleibt ausgewaehlt, auf einem vollen Blatt
    // nichts: Sonst wuerde das naechste Einsetzen das letzte Zeichen ersetzen
    const naechste = naechsteLeere(this.koffer, letzte, richtung);
    if (e.ersetzt?.zeichen && ids.length === 1) this.auswaehlen(zellenVon(letzte));
    else this.auswaehlen(naechste ? this.zellenAn(...naechste) : []);

    const name = (z: Zelle) => `„${this.nameVon(z)}“`;
    if (ids.length > 1) {
      const rest = ids.length - anzahl;
      this.melden(`${anzahl} Zeichen eingesetzt.${rest ? ` Für ${rest} war kein Platz.` : ""}`, true);
    } else if (e.nachbarn.length > 0) {
      const orte = ausweichen.filter((o): o is Ort => !!o);
      if (orte.length > 0) {
        this.#markieren(orte.flatMap(([z, s]) => this.zellenAn(z, s)));
        this.melden(`${e.nachbarn.map(name).join(", ")} liegt jetzt in ${orte.map(ortText).join(", ")}.`, true);
      } else this.melden(`${e.nachbarn.map(name).join(", ")} vom Blatt genommen.`, true);
    } else if (e.ersetzt?.zeichen && e.ersetzt.zeichen !== ids[0]) {
      this.melden(`${name(e.ersetzt)} ersetzt. Es steht wieder in der Liste.`, true);
    } else if (vorher > 0) {
      const anzahlNeu = this.vorkommen(ids[0]).anzahl;
      if (anzahlNeu > 1)
        this.melden(`„${this.#eintraege.get(ids[0])?.zeichen.name}“ ist jetzt ${anzahlNeu}× platziert.`, true);
    }
  }

  async #nachbarnFragen(id: string, e: Einsatz): Promise<"verschieben" | "entfernen" | null> {
    const name = this.#eintraege.get(id)?.zeichen.name ?? "";
    const wer = e.nachbarn.map((n) => `„${this.nameVon(n)}“`).join(" und ");
    const orte = ausweichPlaetze(this.koffer, e);
    const moeglich = orte.every((o): o is Ort => o !== null);
    const wohin = moeglich
      ? `Die nächste freie Zelle ist ${orte.map(ortText).join(" bzw. ")}.`
      : "Auf diesem Blatt ist keine passende Zelle mehr frei.";
    const antwort = await store.fragen(
      "S1-Schild braucht zwei Zellen",
      `„${name}“ ist ein Doppelschild. In der Nachbarzelle liegt schon ${wer}. ${wohin}`,
      [
        { id: "abbrechen", label: "Abbrechen" },
        { id: "entfernen", label: "Vom Blatt nehmen", primaer: !moeglich },
        ...(moeglich ? [{ id: "verschieben", label: `Nach ${ortText(orte[0]!)} verschieben`, primaer: true }] : []),
      ],
    );
    return antwort === "verschieben" || antwort === "entfernen" ? antwort : null;
  }

  /** Verschiebt die gewaehlten Zellen; belegte Ziele tauschen den Platz. */
  verschiebeAuswahl(dz: number, ds: number): void {
    const gewaehlt = this.#gewaehlt;
    if (gewaehlt.length === 0 || (dz === 0 && ds === 0)) return;
    const text = gewaehlt.length > 1 ? `${gewaehlt.length} Zellen verschoben` : "Verschoben";
    const orte = gewaehlt.map((z): Ort => [z.zeile, z.spalte]);
    let neu: string[] = [];
    const ok = this.aendernKoffer(text, (k) => {
      const gruppe = orte.map(([z, s]) => zelleBei(k, z, s)!);
      if (!verschiebe(k, gruppe, dz, ds)) return false;
      neu = gruppe.flatMap(zellenVon);
    });
    if (ok) this.auswaehlen(neu);
    else this.melden("Hier passt die Auswahl nicht hin.");
  }

  /** Verschieben per zweitem Klick: linke obere Ecke der Auswahl kommt nach (`zeile`, `spalte`). */
  verschiebeNach(zeile: number, spalte: number): void {
    this.verschieben = false;
    const belegt = umfassend(this.#gewaehlt.flatMap(zellenVon));
    if (belegt) this.verschiebeAuswahl(zeile - belegt.zeile, spalte - belegt.spalte);
  }

  leeren(): void {
    const weg = this.#gewaehlt;
    if (weg.length === 0) return;
    const text = weg.length > 1 ? `${weg.length} Zellen geleert` : weg[0].zeichen ? "Zeichen entfernt" : "Text entfernt";
    this.aendernKoffer(text, (k) => {
      k.zellen = k.zellen.filter((z) => !weg.some((w) => ueberlappt(w, z)));
    });
    const wieder = weg.length > 1 ? " Die Zeichen stehen wieder in der Liste." : " Es steht wieder in der Liste.";
    this.melden(`${text}.${weg.some((z) => z.zeichen) ? wieder : ""}`, true);
  }

  verbinden(): void {
    const b = this.auswahlBereich;
    if (!b) return;
    const drin = this.koffer.zellen.filter((z) => ueberlappt(z, b));
    if (drin.filter((z) => z.zeichen).length > 1)
      return this.melden("In einer verbundenen Zelle ist nur ein Zeichen möglich.");
    const ganz = (z: Zelle) =>
      z.zeile >= b.zeile &&
      z.spalte >= b.spalte &&
      z.zeile + z.zeilen <= b.zeile + b.zeilen &&
      z.spalte + z.spalten <= b.spalte + b.spalten;
    if (!drin.every(ganz)) return this.melden("Die Auswahl schneidet eine verbundene Zelle an.");
    this.aendernKoffer("Zellen verbunden", (k) => {
      const liste = k.zellen.filter((z) => ueberlappt(z, b));
      const basis = liste.find((z) => z.zeichen) ?? liste[0] ?? this.neueZelle(b, null);
      const text = liste.map((z) => z.text).filter(Boolean).join("\n");
      k.zellen = [...k.zellen.filter((z) => !liste.includes(z)), { ...basis, ...b, text }];
    });
    this.auswaehlen(zellenVon(b));
  }

  trennen(): void {
    const orte = this.#gewaehlt.map((z): Ort => [z.zeile, z.spalte]);
    this.aendernKoffer("Zelle getrennt", (k) => {
      for (const [zeile, spalte] of orte) {
        const z = zelleBei(k, zeile, spalte)!;
        z.zeilen = 1;
        z.spalten = this.breite(z.zeichen);
      }
      k.zellen = k.zellen.filter((z) => z.zeichen || z.text);
    });
  }

  /** Aendert Text oder Aussehen der gewaehlten Zellen. Text in einer leeren Zelle legt sie an. */
  zelleAendern<F extends "text" | "schrift" | "schrift_pt" | "farbe" | "fett" | "darstellung">(feld: F, wert: Zelle[F]): void {
    const b = this.auswahlBereich;
    if (!b) return;
    this.aendernKoffer(
      feld === "text" ? "Text geändert" : "Aussehen geändert",
      (k) => {
        const gewaehlt = k.zellen.filter((z) => zellenVon(z).some((s) => this.auswahl.has(s)));
        if (gewaehlt.length === 0) {
          if (feld !== "text" || !wert) return false;
          const [zeile, spalte] = ortVon([...this.auswahl][0]);
          const z = this.neueZelle({ zeile, spalte, zeilen: 1, spalten: 1 }, null);
          k.zellen.push(z);
          gewaehlt.push(z);
        }
        this.#mitDateinamen(k, () => gewaehlt.forEach((z) => (z[feld] = wert)), feld === "darstellung");
        k.zellen = k.zellen.filter((z) => z.zeichen || z.text || z.zeilen * z.spalten > 1);
      },
      `${feld}:${b.zeile},${b.spalte}`,
    );
  }

  automatischFuellen(o: FuellOptionen): void {
    const offen = this.offeneZeichen;
    let anzahl = 0;
    this.aendernKoffer("Automatisch gefüllt", (k) => {
      const liste = offen.map((z) => ({ id: z.id, kategorie: z.kategorie, breite: this.breite(z.id) }));
      anzahl = fuelle(k, liste, o, (b, id) => this.#zeichenZelle(k, b, id));
      return anzahl > 0;
    });
    const rest = offen.length - anzahl;
    this.melden(`${anzahl} Zeichen platziert.${rest ? ` Für ${rest} war kein Platz.` : ""}`, anzahl > 0);
  }

  // Koffer ------------------------------------------------------------------------------------

  kofferHinzufuegen(): void {
    if (this.stand.koffer.length >= this.info.max_koffer)
      return this.melden(`Mehr als ${this.info.max_koffer} Blätter sind nicht möglich.`);
    this.aendern(`${this.stand.bezeichnung} hinzugefügt`, (u) => {
      u.koffer.push({ ...u.koffer[this.index], ueberschrift: "", nummer: "", zellen: [] });
    });
    this.kofferWaehlen(this.stand.koffer.length - 1);
  }

  /** Kopie des aktuellen Blatts mit allen Zeichen gleich dahinter. */
  kofferDuplizieren(): void {
    if (this.stand.koffer.length >= this.info.max_koffer)
      return this.melden(`Mehr als ${this.info.max_koffer} Blätter sind nicht möglich.`);
    const i = this.index;
    this.aendern(`${this.stand.bezeichnung} dupliziert`, (u) => {
      u.koffer.splice(i + 1, 0, { ...structuredClone(u.koffer[i]), nummer: "" });
    });
    this.kofferWaehlen(i + 1);
    this.melden(`${this.stand.bezeichnung} dupliziert.`, true);
  }

  /** Tauscht das aktuelle Blatt mit dem davor (-1) oder dahinter (1). */
  kofferVerschieben(um: -1 | 1): void {
    const [i, ziel] = [this.index, this.index + um];
    if (ziel < 0 || ziel >= this.stand.koffer.length) return;
    this.aendern(`${this.stand.bezeichnung} verschoben`, (u) => {
      [u.koffer[i], u.koffer[ziel]] = [u.koffer[ziel], u.koffer[i]];
    });
    this.kofferWaehlen(ziel);
  }

  kofferLoeschen(): void {
    if (this.stand.koffer.length < 2) return;
    this.aendern(`${this.stand.bezeichnung} gelöscht`, (u) => void u.koffer.splice(this.index, 1));
    this.kofferWaehlen(this.index);
    this.melden(`${this.stand.bezeichnung} gelöscht. Die Nummern sind angepasst.`, true);
  }

  /** Aendert Einstellungen eines Blatts; Zeichen, die nicht mehr passen, gehen in die Liste. */
  blattAendern(aenderung: Partial<Koffer>, schluesselNeu = "", index = this.index): void {
    let weg = 0;
    this.aendern(
      "Blatt eingestellt",
      (u) => {
        this.#mitDateinamen(u.koffer[index], () => Object.assign(u.koffer[index], aenderung));
        weg = zuschneiden(u.koffer[index]);
      },
      schluesselNeu && `${index}:${schluesselNeu}`,
    );
    if (weg > 0) this.melden(`${weg} Zellen passen nicht mehr ins Raster. Die Zeichen stehen wieder in der Liste.`, true);
  }

  fuerAlle(): void {
    const { format, querformat, spalten, zeilen, darstellung, darstellung_s1 } = this.koffer;
    let weg = 0;
    this.aendern("Format und Raster für alle übernommen", (u) => {
      for (const k of u.koffer) {
        this.#mitDateinamen(k, () =>
          Object.assign(k, { format, querformat, spalten, zeilen, darstellung, darstellung_s1 }),
        );
        weg += zuschneiden(k);
      }
    });
    this.melden(
      `Für alle übernommen.${weg ? ` ${weg} Zellen passten nicht mehr, die Zeichen stehen wieder in der Liste.` : ""}`,
      true,
    );
  }

  // Projekte ----------------------------------------------------------------------------------

  projekteHinzufuegen(neu: UebersichtProjekt[]): void {
    if (neu.length === 0) return;
    const text = neu.length > 1 ? `${neu.length} Projekte hinzugefügt` : "Projekt hinzugefügt";
    this.aendern(text, (u) => void u.projekte.push(...neu));
    const zeichen = neu.reduce((s, p) => s + p.zeichen.length, 0);
    this.melden(`${text}. ${zeichen} Zeichen stehen in der Liste.`, true);
  }

  /** Entfernt ein Projekt. Platzierte Zeichen bleiben auf den Blaettern und in der Liste. */
  projektEntfernen(id: string): void {
    const projekt = this.stand.projekte.find((p) => p.id === id);
    if (!projekt) return;
    const behalten = projekt.zeichen.filter((z) => this.platziert(z.id));
    this.aendern("Projekt entfernt", (u) => {
      u.projekte = u.projekte.flatMap((p): UebersichtProjekt[] => {
        if (p.id !== id) return [p];
        return behalten.length > 0 ? [{ ...p, herkunft: "entfernt", zeichen: behalten }] : [];
      });
    });
    const weg = projekt.zeichen.length - behalten.length;
    this.melden(
      `„${projekt.name}“ entfernt. ${behalten.length} platzierte Zeichen bleiben, ${weg} nicht platzierte sind aus der Liste.`,
      true,
    );
  }

  /** Blendet Zeichen in der Liste aus oder wieder ein. Das gespeicherte Projekt bleibt, wie es ist. */
  ausblenden(ids: string[], ausgeblendet: boolean): void {
    const menge = new Set(ids);
    if (menge.size === 0) return;
    const text = `${menge.size} Zeichen ${ausgeblendet ? "ausgeblendet" : "eingeblendet"}`;
    this.aendern(text, (u) => {
      u.projekte = u.projekte.map((p) =>
        p.zeichen.some((z) => menge.has(z.id))
          ? { ...p, zeichen: p.zeichen.map((z) => (menge.has(z.id) ? { ...z, ausgeblendet } : z)) }
          : p,
      );
    });
    this.melden(`${text}.`, true);
  }

  /** Entfernt ein Zeichen aus der Liste und nach Rueckfrage von allen Blaettern. */
  async zeichenEntfernen(id: string): Promise<void> {
    const name = this.#eintraege.get(id)?.zeichen.name ?? "";
    const { anzahl, koffer } = this.vorkommen(id);
    const wo = `${this.stand.bezeichnung} ${koffer.join(", ")}`;
    if (
      anzahl > 0 &&
      !(await store.bestaetigen("Zeichen entfernen", `„${name}“ liegt ${anzahl}× in ${wo} und wird auch dort entfernt.`, "Entfernen"))
    )
      return;
    this.aendern("Zeichen aus der Liste entfernt", (u) => {
      for (const k of u.koffer) k.zellen = k.zellen.filter((z) => z.zeichen !== id);
      u.projekte = u.projekte
        .map((p) => (p.zeichen.some((z) => z.id === id) ? { ...p, zeichen: p.zeichen.filter((z) => z.id !== id) } : p))
        .filter((p) => p.herkunft !== "vorlagen" || p.zeichen.length > 0);
    });
    this.melden(`„${name}“ aus der Liste entfernt.`, true);
  }

  /** Ergaenzt ein Zeichen direkt aus den Vorlagen; liefert seine Id. */
  vorlageHinzufuegen(v: VorlageInfo, kategorie: string): string {
    const zeichen = zeichenAusVorlage(v, kategorie);
    this.aendern("Zeichen aus den Vorlagen ergänzt", (u) => {
      const i = u.projekte.findIndex((p) => p.herkunft === "vorlagen");
      if (i >= 0) u.projekte[i] = { ...u.projekte[i], zeichen: [...u.projekte[i].zeichen, zeichen] };
      else {
        const config = { ...($state.snapshot(store.config) as DruckConfig), layout: "s2" as const };
        u.projekte.push({ id: neueId(), name: VORLAGEN_GRUPPE, herkunft: "vorlagen", config, zeichen: [zeichen] });
      }
    });
    return zeichen.id;
  }
}

const letzter = <T>(liste: T[]): T | undefined => liste[liste.length - 1];

const ortText = ([zeile, spalte]: Ort): string => `Spalte ${spalte + 1}, Zeile ${zeile + 1}`;

/** Entfernt Zellen, die nicht mehr ins Raster passen; liefert ihre Anzahl. */
function zuschneiden(k: Koffer): number {
  const vorher = k.zellen.length;
  k.zellen = k.zellen.filter((z) => passtInsRaster(z, k));
  return vorher - k.zellen.length;
}

export const uebersicht = new UebersichtStore();
