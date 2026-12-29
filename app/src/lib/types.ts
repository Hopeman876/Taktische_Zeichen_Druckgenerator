// Typen spiegeln die serde-Strukturen aus tz-core / src-tauri wider.

export type ModusId =
  | "ov_staerke"
  | "ort_staerke"
  | "schreiblinie_staerke"
  | "freitext"
  | "ruf"
  | "dateiname"
  | "ohne_text";

export type GrafikPosition = "oben" | "mittig" | "unten";
export type Layout = "s2" | "s1";
export type BlankoArt = "leer" | "s1_leer" | "s1_linien" | "s1_linien_staerke";
export type ExportFormat = "png" | "pdf_einzel" | "pdf_bogen";
export type Spielart = "memory" | "quiz" | "bingo";
export type VorlageFormat = "svg" | "png" | "jpg" | "blanko";

export type VorlageRef = { art: "datei"; pfad: string } | { art: "blanko"; blanko: BlankoArt };

export interface ModusInfo {
  id: ModusId;
  label: string;
  platzhalter: string;
  hat_text: boolean;
}

export interface VorlageInfo {
  name: string;
  format: VorlageFormat;
  vorlage: VorlageRef;
}

export interface Kategorie {
  name: string;
  pfad: string;
  vorlagen: VorlageInfo[];
  unterkategorien: Kategorie[];
  anzahl_gesamt: number;
}

export interface Groesse {
  hoehe_mm: number;
  breite_mm: number;
  beschnitt_mm: number;
  sicherheitsabstand_mm: number;
}

export interface DruckConfig {
  layout: Layout;
  s2: Groesse;
  s1: {
    groesse: Groesse;
    links_prozent: number;
    anzahl_schreiblinien: number;
    staerke_anzeigen: boolean;
  };
  text: {
    font_family: string;
    font_size_pt: number;
    schrift_mitwachsen: boolean;
    zeilenabstand_faktor: number;
    abstand_grafik_text_mm: number;
    text_unten_mm: number;
    staerke_stellen: [number, number, number, number];
    min_schrift_pt: number;
  };
  linien: {
    schreiblinie_mm: number;
    schreiblinie_rand_mm: number;
    schnittlinie_mm: number;
  };
  export: {
    png_dpi: number;
    png_hintergrund_weiss: boolean;
    bogen_rand_horizontal_mm: number;
    bogen_rand_vertikal_mm: number;
    schnittlinien: boolean;
    text_als_pfade: boolean;
    druckhinweis: boolean;
  };
  spiel: {
    karte_mm: number;
    rand_mm: number;
    quiz_spalten: number;
    bingo_feld: number;
    bingo_joker: boolean;
    bingo_karten: number;
    bingo_startwert: number;
  };
  grafik_max_mm: [number, number] | null;
}

export interface ZeichenSpec {
  vorlage: VorlageRef;
  modus: ModusId;
  text: string | null;
  grafik_position: GrafikPosition;
  grafik_max_mm: [number, number] | null;
  drei_zeilen: boolean;
}

/** Einstellbare Parameter eines Zeichens (Vorschau / Auftrag). */
export interface Parameter {
  modus: ModusId;
  text: string | null;
  kopien: number;
  grafik_position: GrafikPosition;
  grafik_max_mm: [number, number] | null;
  drei_zeilen: boolean;
}

/** In der Mehrfachauswahl gemeinsam bearbeitbare Felder. */
export type FeldName = "modus" | "text" | "kopien" | "grafik_position" | "grafik_max_mm";

/** Eintrag im Auftrag (Oberflaeche). */
export interface Posten extends ZeichenSpec {
  id: number;
  name: string;
  kopien: number;
  /** Kategorie-Pfad relativ zum Vorlagenordner ("/"-getrennt), fuer die Gruppierung. */
  kategorie: string;
}

/** Was die Vorschau gerade zeigt. */
export type Ansicht =
  | { art: "vorlage"; vorlage: VorlageInfo; kategorie: string; entwurf: Parameter }
  | { art: "posten"; id: number; entwurf: Parameter }
  | {
      art: "mehrfach";
      ids: number[];
      entwurf: Parameter;
      /** Feld hat bei den gewaehlten Zeichen unterschiedliche Werte (und ist noch unveraendert). */
      gemischt: Record<FeldName, boolean>;
      geaendert: Record<FeldName, boolean>;
    };

export interface Knopf {
  id: string;
  label: string;
  primaer?: boolean;
}

export interface SchriftProblem {
  vorlage: string;
  pfad: string;
  schriften: string[];
}

export interface Hinweis {
  art: string;
  text: string;
}

export interface VorschauAntwort {
  bild: string;
  hinweise: Hinweis[];
  breite_mm: number;
  hoehe_mm: number;
  dritte_zeile_moeglich: boolean;
}

export interface SpielInfo {
  id: Spielart;
  label: string;
  beschreibung: string;
}

/** Gewaehltes Zeichen eines Spiels; `name` = Korrektur des Namens auf der Karte. */
export interface SpielZeichen {
  vorlage: VorlageRef;
  name: string | null;
}

export interface SpielAuftrag {
  art: Spielart;
  zeichen: SpielZeichen[];
  config: DruckConfig;
  ziel_ordner: string;
}

/** Massblatt-Vorschau (ganze Seite). */
export interface MassblattAntwort {
  bild: string;
  breite_mm: number;
  hoehe_mm: number;
}

export interface SpielVorschauAntwort {
  bild: string;
  /** Beschriftung aller Seiten in Druckreihenfolge. */
  seiten: string[];
  /** Namen auf den Karten (Korrektur oder Dateiname), in Reihenfolge der Auswahl. */
  namen: string[];
  hinweise: { position: number; zeichen: string; hinweis: Hinweis }[];
  pro_seite: number;
  spalten: number;
  zeilen: number;
}

/** Raster eines Spiels (Memory: Karten, Quiz: Zellen, Bingo: Feld einer Spielerkarte) plus vorgeschlagene Anzahl Zeichen. */
export interface SpielRasterAntwort extends BogenLayout {
  standard_anzahl: number;
}

export interface BogenLayout {
  seite_w_mm: number;
  seite_h_mm: number;
  querformat: boolean;
  spalten: number;
  zeilen: number;
  /** Groesse eines Rasterplatzes (Karte bzw. Zelle) in mm. */
  zeichen_w_mm: number;
  zeichen_h_mm: number;
}

export interface ExportAuftrag {
  posten: (ZeichenSpec & { kopien: number })[];
  config: DruckConfig;
  format: ExportFormat;
  ziel_ordner: string;
  schnittlinien: boolean | null;
  zeichen_pro_datei: number | null;
}

export interface ExportBericht {
  ordner: string;
  dateien: string[];
  anzahl_zeichen: number;
  anzahl_seiten: number;
  hinweise: { position: number; zeichen: string; hinweis: Hinweis }[];
  bericht_datei: string | null;
  /** Sitzungsdatei (JSON) im Ausgabeordner; leer, wenn sie nicht angelegt werden konnte. */
  session_datei: string | null;
  dauer_ms: number;
}

export interface AppInfo {
  version: string;
  programm: string;
  /** Urheberrechtsvermerk (Jahre und Autor). */
  copyright: string;
  lizenz: string;
  /** Adresse des Quellcodes. */
  quellcode: string;
  /** Desktop-App oder Browser (Web-Server im Container). */
  plattform: "desktop" | "web";
  modi: ModusInfo[];
  spiele: SpielInfo[];
  blanko: Kategorie;
  standard_vorlagen_ordner: string;
  standard_ausgabe_ordner: string;
  werkseinstellungen: DruckConfig;
  daten_ordner: string;
  standard_oberflaeche: Oberflaeche;
  /** Bietet der Server Online-Bingo an? (Desktop-App: nie) */
  online_bingo: boolean;
  /** Bietet der Server Online-Schiffe-versenken an? (Desktop-App: nie) */
  online_schiffe: boolean;
  /** Bietet der Server Online-Memory an? (Desktop-App: nie) */
  online_memory: boolean;
  /** Vorgaben und Grenzen der Uebersichtsblaetter fuer Sortierkoffer. */
  uebersicht: UebersichtInfo;
}

export interface AppEinstellungen {
  config: DruckConfig;
  vorlagen_ordner: string | null;
  ausgabe_ordner: string | null;
  export_format: ExportFormat | null;
  standard_modus: ModusId;
  oberflaeche: Oberflaeche;
  /** Gesehene Touren (nur PC-App; die Web-Version merkt sie je Browser). */
  touren_gesehen: string[];
}

/** Bereichsgroessen der Hauptansicht. */
export interface Oberflaeche {
  kategorien_px: number;
  vorschau_px: number;
  vorlagen_anteil: number;
  vorlagen_zoom: number;
}

/** Ergebnis der Pruefung eines Auftragseintrags. */
export interface PostenPruefung {
  fehler: string | null;
  hinweise: Hinweis[];
}

export interface Fortschritt {
  fertig: number;
  gesamt: number;
  schritt: string;
}

/** Gespeicherter Arbeitsstand (Session-Datei). */
export interface Session {
  format: "tzdg-session";
  version: 1;
  config: DruckConfig;
  posten: (Omit<Posten, "id" | "kategorie"> & { kategorie?: string })[];
}

/** Schriften-Check (tz_core::schriftcheck). */
export type SchriftStatus = "fehlt" | "ersetzt" | "vorhanden";

export interface SchriftEintrag {
  familie: string;
  status: SchriftStatus;
  ersetzt_durch: string[];
  vorlagen: number;
  beispiele: string[];
  dateien: string[];
}

export interface SchriftBericht {
  vorlagen: number;
  nicht_lesbar: string[];
  schriften: SchriftEintrag[];
  /** Bericht als Text (zum Speichern). */
  text: string;
}

export interface SchriftExport {
  dateien: number;
  ordner: string;
}

// Uebersichtsblaetter fuer Sortierkoffer (tz_core::uebersicht) ---------------------------------

export type BlattFormat = "a4" | "a5" | "a6";
/** „dateiname“: nur Grafik, dazu der Dateiname als aenderbarer Text der Zelle. */
/** Anordnung von Logo und Text auf einer seitlichen Beschriftung. */
export type LabelLayout = "logo_links" | "zentriert" | "logo_rechts";

export type Darstellung = "grafik" | "exportiert" | "dateiname";
/** Projekt, entferntes Projekt mit behaltenen Zeichen oder aus den Vorlagen ergaenzt. */
export type Herkunft = "projekt" | "entfernt" | "vorlagen";

export interface UebersichtZeichen extends ZeichenSpec {
  id: string;
  name: string;
  kategorie: string;
  /** In der Liste ausgeblendet, solange es nicht platziert ist. */
  ausgeblendet?: boolean;
}

export interface UebersichtProjekt {
  id: string;
  name: string;
  herkunft: Herkunft;
  config: DruckConfig;
  zeichen: UebersichtZeichen[];
}

/** Belegte oder verbundene Zelle; `zeile`/`spalte` ab 0. */
export interface Zelle {
  zeile: number;
  spalte: number;
  zeilen: number;
  spalten: number;
  zeichen: string | null;
  darstellung: Darstellung | null;
  text: string;
  schrift: string | null;
  schrift_pt: number;
  farbe: string;
  fett: boolean;
}

export interface Koffer {
  ueberschrift: string;
  ueberschrift_pt: number;
  ueberschrift_farbe: string;
  /** Leer = automatisch („Koffer 1 von 3“). */
  nummer: string;
  nummer_zeigen: boolean;
  format: BlattFormat;
  querformat: boolean;
  spalten: number;
  zeilen: number;
  /** S2-Schilder und Zeichen aus den Vorlagen. */
  darstellung: Darstellung;
  /** S1-Doppelschilder. */
  darstellung_s1: Darstellung;
  logo_zeigen: boolean;
  eigentuemer_zeigen: boolean;
  zellen: Zelle[];
}

export interface Beschriftung {
  breite_mm: number;
  hoehe_mm: number;
  anzahl: number;
  abstand_mm: number;
  schrift_pt: number;
  layout: LabelLayout;
  nummer_zeigen: boolean;
  logo_zeigen: boolean;
  eigentuemer_zeigen: boolean;
}

export interface Uebersicht {
  bezeichnung: string;
  eigentuemer: string;
  /** Data-URL (PNG, JPG oder SVG). */
  logo: string | null;
  schrift: string;
  projekte: UebersichtProjekt[];
  koffer: Koffer[];
  beschriftung: Beschriftung;
}

export interface BlattMasse {
  format: BlattFormat;
  breite_mm: number;
  hoehe_mm: number;
  rand_mm: number;
  kopf_mm: number;
  logo_mm: [number, number];
  schrift_faktor: number;
}

export interface UebersichtInfo {
  standard: Uebersicht;
  standard_zelle: Zelle;
  formate: BlattMasse[];
  max_spalten: number;
  max_zeilen: number;
  max_koffer: number;
  max_beschriftungen: number;
  schrift_pt: [number, number];
  min_beschriftung_mm: [number, number];
  zelle_innen_mm: number;
  grafik_fehlt: string;
  session_format: string;
  session_version: number;
  session_endung: string;
}

/** Uebersichtsdatei (`*.tzdg-uebersicht.json`). */
export interface UebersichtSession {
  format: string;
  version: number;
  uebersicht: Uebersicht;
}

/** Gefundene Datei eines Zeichens; `fehlt` = Grafik nicht gefunden. */
export interface GrafikStatus {
  id: string;
  pfad: string | null;
  fehlt: boolean;
}

export type UebersichtTeil = "blaetter" | "beschriftungen";

export interface UebersichtVorschau {
  bild: string;
  seiten: number;
  breite_mm: number;
  hoehe_mm: number;
  hinweise: ExportBericht["hinweise"];
}

export interface UebersichtAuftrag {
  uebersicht: Uebersicht;
  blaetter: boolean;
  beschriftungen: boolean;
  text_als_pfade: boolean;
  vorlagen_ordner: string;
  ziel_ordner: string;
}

/** Unter diesem Namen steht eine auf dem Server gespeicherte Datei in ihrer Liste. */
export interface Gespeichert {
  datei: string;
  name: string;
}

/** Dauerhaft gespeicherte Uebersicht der Web-App. */
export interface UebersichtEintrag extends Gespeichert {
  /** Anzahl Koffer. */
  koffer: number;
  /** Anzahl Zeichen auf den Blaettern. */
  zeichen: number;
  ueberschriften: string[];
  /** Millisekunden seit 1970. */
  geaendert: number;
}

/** Dauerhaft gespeichertes Projekt der Web-App. */
export interface ProjektEintrag {
  datei: string;
  name: string;
  layout: Layout;
  anzahl: number;
  /** Millisekunden seit 1970. */
  geaendert: number;
  bilder: string[];
}
