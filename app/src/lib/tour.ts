// Schritte der Einfuehrungstouren (Druckgenerator und Spiele-Server). `ziel` = Wert des Attributs
// data-tour im Layout.

import type { Spielart } from "./types";

/** Dialog, den die Tour fuer einen Schritt oeffnet (und danach wieder schliesst). */
export type TourDialog = "spiel";

export interface TourSchritt {
  ziel: string | null;
  titel: string;
  text: string;
  dialog?: TourDialog;
  /** Spielart, die der Schritt braucht (z. B. Bingo fuer die Online-Knoepfe). */
  spielart?: Spielart;
  /** Schritt nur zeigen, wenn Online-Bingo verfuegbar ist (Web-Version mit ONLINE_BINGO). */
  nurOnlineBingo?: boolean;
  /** Schritt nur zeigen, wenn Online-Schiffe-versenken verfuegbar ist (Web-Version mit ONLINE_SCHIFFE). */
  nurOnlineSchiffe?: boolean;
}

// Schritte des Spiele-Dialogs, die beide Touren zeigen ---------------------------------------

const SPIEL_ART: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-art",
  text:
    "Memory: je Zeichen zwei Karten zum Ausschneiden – eine mit der Grafik, eine mit dem Namen. " +
    "Schiffe versenken: A4 quer im Raster (A1, B2 …) mit einer gleich angeordneten Lösungsseite. " +
    "Bingo: Spielerkarten mit ausgelosten Grafiken, Ziehkarten mit den Namen und eine Kontrollliste.",
};

const SPIEL_ANZAHL: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-anzahl",
  text:
    "Gib vor, wie viele Zeichen das Spiel haben soll. Rechts siehst du, wie viele schon gewählt sind und " +
    "wie viele noch fehlen. Bei Schiffe versenken legst du zusätzlich die Spalten fest; die Zeilen ergeben sich daraus. " +
    "Beim Bingo wählst du Feldgröße, Joker, Anzahl der Spielerkarten und den Startwert der Auslosung.",
};

const SPIEL_WAEHLEN: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-waehlen",
  text:
    "Kategorie wählen oder suchen und die gewünschten Zeichen anklicken – gewählte Zeichen bekommen einen " +
    "Haken. Ein zweiter Klick entfernt sie wieder.",
};

const SPIEL_AUSWAHL: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-auswahl",
  text:
    "Die gewählten Zeichen in Druckreihenfolge. Den Namen auf der Karte kannst du hier korrigieren. " +
    "Am Griff ⠿ ziehen oder mit ▲▼ (Alt + Pfeiltaste) verschieben, ✕ entfernt ein Zeichen.",
};

const SPIEL_ZUFALL: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-zufall",
  text:
    "„Zufällig…“ wählt Zeichen aus Ordnern, die du ankreuzt – rein zufällig oder gleichmäßig über die " +
    "Ordner verteilt, als Ergänzung oder Ersatz der Auswahl. „Mischen“ bringt die Auswahl in eine " +
    "zufällige Reihenfolge, „Leeren“ entfernt alle Zeichen.",
};

const SPIEL_VORSCHAU: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-vorschau",
  text:
    "So werden die Bögen gedruckt – mit den Pfeilen blätterst du durch die Seiten, ein Klick vergrößert " +
    "eine Seite. Hinweise, z.B. zu langen Namen, stehen darunter.",
};

const SPIEL_ONLINE: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-online",
  spielart: "bingo",
  text:
    "Bingo geht auch am Handy: Bezeichnung und Modus wählen, dann „Online spielen…“. Es öffnet sich die " +
    "Seite der Spielleitung mit Teilnahme-Link und QR-Code. Dort startest du die Runden, ziehst die " +
    "Zeichen und siehst über „Karte“ die Karte jedes Teilnehmers mit seinen Markierungen.",
};

const SPIEL_SCHIFFE_ONLINE: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-online-schiffe",
  spielart: "quiz",
  text:
    "Schiffe versenken geht auch online: zwei Teams am Handy, eine Spielleitung. Treffer zum Sieg wählen, " +
    "dann „Online spielen…“. Für mehrere Runden nimmst du am besten doppelt so viele Zeichen wie Felder – " +
    "jede Runde bekommt neu gemischte Zeichen. Ein Team wählt ein Feld, das andere benennt das Zeichen, " +
    "die Spielleitung entscheidet: Treffer oder abgewehrt.",
};

const SPIEL_SITZUNGEN: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-sitzungen",
  spielart: "bingo",
  text:
    "„Sitzungen…“ listet alle Spielsitzungen von Online-Bingo und Schiffe versenken. Mit „Öffnen“ " +
    "übernimmst du die Spielleitung auf diesem Gerät – auch wenn die Sitzung auf einem anderen angelegt " +
    "wurde. „Löschen“ beendet eine Sitzung samt Teilnehmern und Runden.",
};

export const TOUR_SCHRITTE: TourSchritt[] = [
  {
    ziel: null,
    titel: "Willkommen!",
    text:
      "Diese kurze Tour zeigt dir in wenigen Minuten, wie du taktische Zeichen für den Druck vorbereitest. " +
      "Du kannst sie jederzeit über das ?-Menü erneut starten.",
  },
  {
    ziel: "kategorien",
    titel: "1. Kategorien",
    text:
      "Hier siehst du die Ordner deines Vorlagenordners. Jeder Ordner ist eine Kategorie. " +
      "Ganz unten findest du die Blanko-Zeichen ohne Grafik.",
  },
  {
    ziel: "vorlagen",
    titel: "2. Vorlagen",
    text:
      "Die Zeichen der gewählten Kategorie. Ein Klick zeigt eine Vorlage groß in der Vorschau – sie landet " +
      "dabei noch nicht im Auftrag. Mit dem Regler (oder Strg + Mausrad) änderst du die Größe der Bilder.",
  },
  {
    ziel: "vorschau",
    titel: "3. Vorschau und Parameter",
    text:
      "So sieht das fertige Zeichen aus. Stelle Modus, Text und Anzahl ein und klicke auf „Hinzufügen“. " +
      "Dieselbe Vorlage kannst du mehrfach mit anderem Text hinzufügen.",
  },
  {
    ziel: "auftrag",
    titel: "4. Auftrag",
    text:
      "Alle Zeichen, die exportiert werden – nach Kategorien gruppiert. Mit den Checkboxen wählst du mehrere " +
      "Zeichen aus und bearbeitest sie gemeinsam in der Vorschau. Rot markierte Zeilen haben ein Problem " +
      "(Tooltip zeigt Details). Änderungen übernimmst du mit „Änderung speichern“.",
  },
  {
    ziel: "layout",
    titel: "5. Schild-Typ und Standard-Modus",
    text:
      "S2 = Einzelschild, S1 = Doppelschild mit Schreiblinien. Der Standard-Modus wird für neu angeklickte " +
      "Vorlagen verwendet.",
  },
  {
    ziel: "einstellungen",
    titel: "6. Größe festlegen",
    text:
      "In den Einstellungen (Reiter „Größe & Layout“) legst du Höhe und Breite der Zeichen fest – getrennt " +
      "für S2 und S1 – sowie Beschnittzugabe und Sicherheitsabstand für die Druckerei. Darunter siehst du " +
      "die Dateigröße inklusive Beschnitt und das fertige Endformat. Auch Schrift, Aufteilung des " +
      "Doppelschilds und die maximale Grafikgröße stellst du hier ein – mit Live-Vorschau.",
  },
  {
    ziel: "export",
    titel: "7. Exportieren",
    text:
      "Erzeugt PDF-Einzelzeichen (für Druckereien), einen PDF-Schnittbogen auf A4 oder PNG-Dateien. " +
      "Hinweise zum Export werden zusätzlich in „Hinweise.txt“ im Ausgabeordner gespeichert.",
  },
  {
    ziel: "export",
    titel: "8. Maßblatt zur Kontrolle",
    text:
      "Die erste Seite jedes Exports ist ein Maßblatt: ein Zeichen in Originalgröße mit Beschnitt-, Schnitt- " +
      "und Sicherheitslinien, Bemaßung und einem 100-mm-Kontrollmaß. Damit prüfst du nach dem Drucken, ob " +
      "die Größe stimmt, und klärst sie schnell mit der Druckerei. In den Einstellungen gibt es dieselbe " +
      "Ansicht zoombar (Knopf unter der Live-Vorschau).",
  },
  {
    ziel: "spiele",
    titel: "9. Spiele für die Ausbildung",
    text:
      "Neben Schildern druckst du hier Lernspiele für die Ausbildung. Im nächsten Schritt öffnet die Tour " +
      "den Spiele-Dialog und zeigt dir, wie er funktioniert.",
  },
  { ...SPIEL_ART, dialog: "spiel", titel: "Spiele: Memory, Schiffe versenken oder Bingo" },
  { ...SPIEL_ANZAHL, dialog: "spiel", titel: "Spiele: Anzahl Zeichen" },
  { ...SPIEL_WAEHLEN, dialog: "spiel", titel: "Spiele: Zeichen wählen" },
  { ...SPIEL_AUSWAHL, dialog: "spiel", titel: "Spiele: Auswahl und Reihenfolge" },
  { ...SPIEL_ZUFALL, dialog: "spiel", titel: "Spiele: Zufällig und Mischen" },
  { ...SPIEL_VORSCHAU, dialog: "spiel", titel: "Spiele: Vorschau der Druckbögen" },
  {
    ziel: "spiel-drucken",
    dialog: "spiel",
    titel: "Spiele: Drucken",
    text:
      "Erstellt ein PDF im Ausgabeordner. Dazu wird eine Sitzungsdatei gespeichert, mit der sich das " +
      "Spiel später genauso wieder erzeugen lässt.",
  },
  { ...SPIEL_ONLINE, dialog: "spiel", nurOnlineBingo: true, titel: "Spiele: Online-Bingo" },
  { ...SPIEL_SCHIFFE_ONLINE, dialog: "spiel", nurOnlineSchiffe: true, titel: "Spiele: Schiffe versenken online" },
  { ...SPIEL_SITZUNGEN, dialog: "spiel", nurOnlineBingo: true, titel: "Spiele: Spielsitzungen" },
  {
    ziel: "hilfe",
    titel: "Fertig!",
    text: "Über das ?-Menü erreichst du diese Tour und die Programminformationen jederzeit wieder. Viel Erfolg!",
  },
];

/** Tour des Spiele-Servers: Der Spiele-Dialog ist dort die ganze Seite. */
export const SPIELE_TOUR_SCHRITTE: TourSchritt[] = [
  {
    ziel: null,
    titel: "Willkommen!",
    text:
      "Diese kurze Tour zeigt dir, wie du Lernspiele mit taktischen Zeichen erstellst – als PDF zum " +
      "Ausdrucken oder online am Handy (Bingo, Schiffe versenken). Du kannst sie jederzeit über „Tour“ oben erneut starten.",
  },
  { ...SPIEL_ART, titel: "1. Memory, Schiffe versenken oder Bingo" },
  { ...SPIEL_ANZAHL, titel: "2. Anzahl Zeichen" },
  { ...SPIEL_WAEHLEN, titel: "3. Zeichen wählen" },
  { ...SPIEL_AUSWAHL, titel: "4. Auswahl und Reihenfolge" },
  {
    ziel: "spiel-sets",
    titel: "5. Zeichen-Sets",
    text:
      "„Als Set speichern…“ legt die Auswahl unter einem Namen ab, z. B. „Grundausbildung“; über die Liste " +
      "lädst du ein Set wieder. „Sets verwalten…“ zeigt alle Sets zum Umbenennen und Löschen, ohne sie " +
      "vorher zu laden. Sets gelten für alle mit dem Zugangscode.",
  },
  { ...SPIEL_ZUFALL, titel: "6. Zufällig und Mischen" },
  { ...SPIEL_VORSCHAU, titel: "7. Vorschau der Druckbögen" },
  {
    ziel: "spiel-drucken",
    titel: "8. Drucken",
    text: "Erstellt das PDF zum Herunterladen. Beim Bingo gibt es dazu Ziehkarten und eine Kontrollliste.",
  },
  { ...SPIEL_ONLINE, titel: "9. Online-Bingo" },
  { ...SPIEL_SCHIFFE_ONLINE, titel: "10. Schiffe versenken online" },
  { ...SPIEL_SITZUNGEN, titel: "11. Spielsitzungen" },
  {
    ziel: "spiele-einstellungen",
    titel: "12. Einstellungen",
    text:
      "Kartengröße und Seitenrand für Memory, die Schrift der Namen und „Schriften prüfen…“. Mit „Auf " +
      "Standardeinstellungen setzen“ stehen alle Spiel-Einstellungen nach einer Rückfrage wieder auf den " +
      "Standardwerten.",
  },
  {
    ziel: "spiele-tour",
    titel: "Fertig!",
    text: "Über „Tour“ erreichst du diese Einführung jederzeit wieder. Viel Spaß beim Ausbilden!",
  },
];
