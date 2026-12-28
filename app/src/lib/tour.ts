// Schritte der Einfuehrungstouren (Druckgenerator und Spiele-Server). `ziel` = Wert des Attributs
// data-tour im Layout.

import type { BeispielSeite } from "./tourBeispielSeiten";
import type { Spielart } from "./types";

/** Dialog, den die Tour fuer einen Schritt oeffnet (und danach wieder schliesst). */
export type TourDialog = "spiel" | "einstellungen" | "export" | "massblatt";

/** Reiter des Spiele-Dialogs im Telefon-Layout. */
export type SpielBereich = "waehlen" | "auswahl" | "vorschau";

/** Reiter des Druckgenerators im Telefon-Layout. */
export type AppBereich = "kategorien" | "vorlagen" | "auftrag" | "vorschau";

export interface TourSchritt {
  ziel: string | null;
  titel: string;
  text: string;
  dialog?: TourDialog;
  /** Leitungsseite, die die Tour mit Beispieldaten zeigt (das Ziel liegt auf dieser Seite). */
  seite?: BeispielSeite;
  /** Startseite (true) oder Arbeitsansicht (false) zeigen; ohne Angabe bleibt die Ansicht. */
  startseite?: boolean;
  /** Reiter, den der Spiele-Dialog im Telefon-Layout dafuer zeigen muss. */
  bereich?: SpielBereich;
  /** Reiter, den der Druckgenerator im Telefon-Layout dafuer zeigen muss. */
  appBereich?: AppBereich;
  /** Spielart, die der Schritt braucht (z. B. Bingo fuer die Online-Knoepfe). */
  spielart?: Spielart;
  /** Schritt nur am PC oder nur im Telefon-Layout zeigen (ohne Angabe: beide). */
  nur?: "pc" | "telefon";
  /** Schritt nur zeigen, wenn Online-Bingo verfuegbar ist (Web-Version mit ONLINE_BINGO). */
  nurOnlineBingo?: boolean;
  /** Schritt nur zeigen, wenn Online-Schiffe-versenken verfuegbar ist (Web-Version mit ONLINE_SCHIFFE). */
  nurOnlineSchiffe?: boolean;
  /** Schritt nur zeigen, wenn Online-Memory verfuegbar ist (Web-Version mit ONLINE_MEMORY). */
  nurOnlineMemory?: boolean;
  /** Schritt nur zeigen, wenn mindestens ein Online-Spiel verfuegbar ist. */
  nurOnlineSpiel?: boolean;
}

// Schritte des Spiele-Dialogs, die beide Touren zeigen ---------------------------------------

const SPIEL_ART: Omit<TourSchritt, "titel"> = {
  ziel: "spiel-art",
  text:
    "Hier steht, welches Spiel du gerade erstellst. Ein anderes wählst du auf der Startseite. " +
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
  bereich: "waehlen",
  ziel: "spiel-waehlen",
  text:
    "Kategorie wählen oder suchen und die gewünschten Zeichen anklicken – gewählte Zeichen bekommen einen " +
    "Haken. Ein zweiter Klick entfernt sie wieder.",
};

const SPIEL_AUSWAHL: Omit<TourSchritt, "titel"> = {
  bereich: "auswahl",
  ziel: "spiel-auswahl",
  text:
    "Die gewählten Zeichen in Druckreihenfolge. Den Namen auf der Karte kannst du hier korrigieren. " +
    "Am Griff ⠿ ziehen oder mit ▲▼ (Alt + Pfeiltaste) verschieben, ✕ entfernt ein Zeichen.",
};

const SPIEL_SETS: Omit<TourSchritt, "titel"> = {
  bereich: "auswahl",
  ziel: "spiel-sets",
  text:
    "„Als Set speichern…“ legt die Auswahl unter einem Namen ab, z. B. „Grundausbildung“; über die Liste " +
    "lädst du ein Set wieder. „Sets verwalten…“ importiert und exportiert Sets als Datei, macht aus einem " +
    "Projekt ein Set und dient zum Umbenennen und Löschen.",
};

const SPIEL_ZUFALL: Omit<TourSchritt, "titel"> = {
  bereich: "auswahl",
  ziel: "spiel-zufall",
  text:
    "„Zufällig…“ wählt Zeichen aus Ordnern, die du ankreuzt – rein zufällig oder gleichmäßig über die " +
    "Ordner verteilt, als Ergänzung oder Ersatz der Auswahl. „Mischen“ bringt die Auswahl in eine " +
    "zufällige Reihenfolge, „Leeren“ entfernt alle Zeichen.",
};

const SPIEL_VORSCHAU: Omit<TourSchritt, "titel"> = {
  bereich: "vorschau",
  ziel: "spiel-vorschau",
  text:
    "So werden die Bögen gedruckt – mit den Pfeilen blätterst du durch die Seiten, ein Klick vergrößert " +
    "eine Seite. Hinweise, z.B. zu langen Namen, stehen darunter.",
};

/** Online-Schritt mit Kurztitel; die Touren setzen die Nummer davor. */
type OnlineSchritt = Omit<TourSchritt, "titel"> & { kurz: string };

const BINGO_ONLINE: OnlineSchritt[] = ([
  {
    kurz: "Online-Bingo",
    ziel: "spiel-online",
    text:
      "Bingo geht auch am Handy. Die Zeichen wählst du wie zum Drucken. Die Bezeichnung ist freiwillig, " +
      "z. B. „Ausbildungsabend 12.01.“, und erscheint später in der Übersicht der Spielsitzungen.",
  },
  {
    kurz: "Online-Bingo: Modus",
    ziel: "spiel-online-modus",
    text:
      "Vor Ort: Die gezogenen Zeichen sieht nur die Spielleitung, z. B. am Beamer. Verteilt: Sie erscheinen " +
      "auch auf allen Handys. Den Modus kannst du auf der Leitungsseite noch umstellen.",
  },
  {
    kurz: "Online-Bingo: Starten",
    ziel: "spiel-online-start",
    text:
      "„Online spielen…“ öffnet die Seite der Spielleitung. Ihre Adresse ist dein Leitungs-Link: als " +
      "Lesezeichen speichern und nicht weitergeben.",
  },
  {
    kurz: "Online-Bingo: Teilnehmer",
    ziel: "bingo-teilnehmer",
    seite: "bingo-warten",
    text:
      "Auf der Leitungsseite zeigst du den QR-Code oder gibst den Teilnahme-Link weiter. Jeder tritt am Handy " +
      "mit seinem Namen bei, ohne Konto und ohne Zugangscode.",
  },
  {
    kurz: "Online-Bingo: Runde",
    ziel: "bingo-runde",
    seite: "bingo-runde",
    text:
      "Sind alle da, legst du Feldgröße und Joker fest und startest die Runde. Erst dann bekommt jeder seine " +
      "Karte. „Zeichen ziehen“ zieht das nächste Zeichen, „Groß anzeigen“ zeigt es für den Beamer.",
  },
  {
    kurz: "Online-Bingo: Bingo!",
    ziel: "bingo-meldung",
    seite: "bingo-meldung",
    text:
      "Meldet jemand Bingo, ertönt ein Signal und du siehst seine Karte mit der Gewinnreihe. Über „Karte“ " +
      "siehst du jederzeit die Markierungen jedes Teilnehmers. Danach weiterspielen oder die Runde beenden.",
  },
] satisfies OnlineSchritt[]).map((s) => ({ ...s, spielart: "bingo", nurOnlineBingo: true }));

const SCHIFFE_ONLINE: OnlineSchritt[] = ([
  {
    kurz: "Schiffe versenken online",
    ziel: "spiel-online-schiffe",
    text:
      "Zwei Teams spielen am Handy gegeneinander, du leitest das Spiel. Beide Teams haben dasselbe Blatt. " +
      "Die Bezeichnung ist freiwillig und erscheint in der Übersicht der Spielsitzungen.",
  },
  {
    kurz: "Schiffe versenken: Treffer zum Sieg",
    ziel: "spiel-schiffe-ziel",
    text:
      "Mit so vielen Treffern gewinnt ein Team die Runde. Für mehrere Runden nimmst du am besten doppelt so " +
      "viele Zeichen wie Felder (Knopf „… Zeichen für mehrere Runden“). Jede Runde bekommt neu gemischte Zeichen.",
  },
  {
    kurz: "Schiffe versenken: Starten",
    ziel: "spiel-schiffe-start",
    text:
      "„Online spielen…“ öffnet die Seite der Spielleitung mit QR-Code und Teilnahme-Link. Jeder tritt mit " +
      "Namen einem Team bei. Teamnamen änderst du dort, mit ← / → setzt du jemanden ins andere Team.",
  },
  {
    kurz: "Schiffe versenken: Ein Zug",
    ziel: "schiffe-zug",
    seite: "schiffe-runde",
    text:
      "Die erste Runde beginnt ein zufälliges Team, danach der Verlierer. Das Team am Zug wählt ein Feld. " +
      "Du siehst das Zeichen, der Name ist eingeklappt. Das andere Team sieht es ohne Namen am Handy und nennt ihn dir.",
  },
  {
    kurz: "Schiffe versenken: Entscheiden",
    ziel: "schiffe-entscheiden",
    seite: "schiffe-runde",
    text:
      "Richtig benannt heißt abgewehrt (Schild), nicht benannt heißt Treffer (Stern). Das Feld färbt sich in " +
      "der Farbe des Teams, das den Punkt bekommt. Danach ist das andere Team dran.",
  },
  {
    kurz: "Schiffe versenken: Historie",
    ziel: "schiffe-historie",
    seite: "schiffe-historie",
    text:
      "Die Historie zeigt jedes Zeichen mit Lage, Ergebnis und wer im Team es gewählt hat. Ein Klick auf die " +
      "Miniatur zeigt es groß, gut für die Nachbesprechung. Gewonnene Runden zählen mit.",
  },
] satisfies OnlineSchritt[]).map((s) => ({ ...s, spielart: "quiz", nurOnlineSchiffe: true }));

const MEMORY_ONLINE: OnlineSchritt[] = ([
  {
    kurz: "Bilder statt Namen",
    ziel: "spiel-paarbilder",
    bereich: "auswahl",
    text:
      "Zu jedem Paar gehören das Zeichen und sein Name. Über „＋ Bild“ hinterlegst du statt des Namens ein Bild, " +
      "z. B. ein Foto des echten Fahrzeugs. Es bleibt gespeichert und ist bei jedem weiteren Spiel wieder da.",
  },
  {
    kurz: "Online-Memory",
    ziel: "spiel-online-memory",
    text:
      "Jeder für sich: Alle decken reihum Karten auf. Zwei Teams: Die Teams wechseln sich ab. Die Bezeichnung ist " +
      "freiwillig und erscheint in der Übersicht der Spielsitzungen.",
  },
  {
    kurz: "Online-Memory: Starten",
    ziel: "spiel-memory-start",
    text:
      "„Online spielen…“ öffnet die Seite der Spielleitung. Ihre Adresse ist dein Leitungs-Link: als " +
      "Lesezeichen speichern und nicht weitergeben.",
  },
  {
    kurz: "Online-Memory: Mitspieler",
    ziel: "memory-teilnahme",
    seite: "memory-runde",
    text: "Zeig den QR-Code oder gib den Teilnahme-Link weiter. Jeder tritt am Handy mit seinem Namen bei, ohne Zugangscode.",
  },
  {
    kurz: "Online-Memory: Runde",
    ziel: "memory-runde",
    seite: "memory-runde",
    text:
      "Alle sehen dasselbe Feld. Wer ein Paar findet, ist noch einmal dran. Sonst werden die Karten nach ein paar " +
      "Sekunden wieder verdeckt. „Groß anzeigen“ ist für den Beamer. Karten kannst du auch selbst aufdecken.",
  },
] satisfies OnlineSchritt[]).map((s) => ({ ...s, spielart: "memory", nurOnlineMemory: true }));

const SPIEL_SITZUNGEN: Omit<TourSchritt, "titel"> = {
  ziel: "sitzungen-liste",
  seite: "sitzungen",
  nurOnlineSpiel: true,
  text:
    "„Sitzungen…“ listet alle Spielsitzungen von Online-Bingo, Schiffe versenken und Memory. Mit „Öffnen“ " +
    "übernimmst du die Spielleitung auf diesem Gerät, auch wenn die Sitzung auf einem anderen angelegt " +
    "wurde. „Löschen“ beendet eine Sitzung samt Teilnehmern und Runden.",
};

/** Bereiche mit eigener Tour (Druckgenerator und Spiele-Server). */
export type TourBereich =
  | "startseite"
  | "projekt"
  | "uebersicht"
  | "einstellungen"
  | "export"
  | "spiele"
  | "online-bingo"
  | "online-schiffe"
  | "online-memory";

const HILFE_SCHRITT: TourSchritt = {
  ziel: "hilfe",
  startseite: true,
  titel: "Hilfe und Touren",
  text: "Über das ? startest du jede Tour einzeln noch einmal, auch in den Dialogen.",
};

const STARTSEITE_SCHRITTE: TourSchritt[] = [
  {
    ziel: null,
    startseite: true,
    titel: "Willkommen!",
    text:
      "Hier bereitest du taktische Zeichen für den Druck vor und erstellst Spiele für die Ausbildung. " +
      "Jeder Bereich zeigt dir beim ersten Öffnen kurz, wie er funktioniert.",
  },
  {
    ziel: "startseite",
    startseite: true,
    titel: "Was möchtest du machen?",
    text:
      "Oben beginnst du ein neues Projekt, öffnest ein gespeichertes oder beschriftest deine Sortierkoffer. " +
      "Darunter erstellst du Spiele. " +
      "Ist schon ein Projekt offen, bringt dich „Projekt fortsetzen“ dorthin zurück.",
  },
  HILFE_SCHRITT,
];

const PROJEKT_SCHRITTE: TourSchritt[] = ([
  {
    ziel: "kategorien",
    appBereich: "kategorien",
    titel: "1. Kategorien",
    text:
      "Hier siehst du die Ordner deines Vorlagenordners. Jeder Ordner ist eine Kategorie. " +
      "Ganz unten findest du die Blanko-Zeichen ohne Grafik.",
  },
  {
    ziel: "vorlagen",
    appBereich: "vorlagen",
    titel: "2. Vorlagen",
    text:
      "Die Zeichen der gewählten Kategorie. Ein Klick zeigt eine Vorlage groß in der Vorschau – sie landet " +
      "dabei noch nicht im Projekt. Hakst du mehrere an, fügst du sie unten " +
      "gemeinsam hinzu. Mit dem Regler (oder Strg + Mausrad) änderst du die Größe der Bilder.",
  },
  {
    ziel: "vorschau",
    appBereich: "vorschau",
    titel: "3. Vorschau und Parameter",
    text:
      "So sieht das fertige Zeichen aus. Stelle Modus, Text und Anzahl ein und klicke auf „Hinzufügen“. " +
      "Dieselbe Vorlage kannst du mehrfach mit anderem Text hinzufügen.",
  },
  {
    ziel: "auftrag",
    appBereich: "auftrag",
    titel: "4. Projekt",
    text:
      "Dein Projekt: alle Zeichen, die exportiert werden – nach Kategorien gruppiert. Mit den Checkboxen wählst du mehrere " +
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
    ziel: "projekt-dateien",
    titel: "6. Projekt speichern und öffnen",
    text:
      "Speichere das Projekt, um später daran weiterzuarbeiten. „Projekt öffnen…“ lädt es wieder und " +
      "nimmt auch Zeichen-Sets aus den Spielen an. Gespeicherte " +
      "Projekte brauchst du auch, um deine Sortierkoffer zu beschriften.",
  },
  {
    ziel: "export",
    titel: "7. Exportieren",
    text: "Ist alles fertig, erzeugst du hier PDF- oder PNG-Dateien. Den Exportdialog erklärt eine eigene kurze Tour.",
  },
  {
    ziel: "zur-startseite",
    titel: "8. Zurück zur Startseite",
    text: "Mit diesem Knopf kommst du jederzeit zurück. Dein Projekt bleibt dabei geöffnet.",
  },
] satisfies TourSchritt[]).map((s) => ({ ...s, startseite: false }));

const UEBERSICHT_SCHRITTE: TourSchritt[] = [
  {
    ziel: null,
    titel: "Sortierkoffer beschriften",
    text:
      "Hier erstellst du für jeden Koffer ein Übersichtsblatt, das zeigt, welches Zeichen in welchem Fach liegt. " +
      "Dazu gibt es passende Beschriftungen für die Seiten der Koffer.",
  },
  {
    ziel: "uebersicht-projekte",
    nur: "pc",
    titel: "Projekte hinzufügen",
    text:
      "Unter „Projekte…“ fügst du ein oder mehrere gespeicherte Projekte hinzu, auch S1 und S2 gemischt. " +
      "Ihre Zeichen erscheinen dann in der Liste.",
  },
  {
    ziel: "uebersicht-liste",
    nur: "pc",
    titel: "Zeichen einsetzen",
    text:
      "Zieh ein Zeichen aus der Liste auf das Blatt. Oder klicke zuerst auf eine Zelle und dann auf „Einsetzen“, " +
      "danach geht es mit der nächsten freien Zelle weiter. Schneller geht es im Suchfeld: Name tippen, Enter. " +
      "Der grüne Haken zeigt, in welchem Koffer ein Zeichen schon liegt.",
  },
  {
    ziel: "uebersicht-blatt",
    nur: "pc",
    titel: "Zeichen verschieben",
    text:
      "Zieh ein Zeichen an eine andere Stelle, belegte Zellen tauschen den Platz. Mit Strg oder einem " +
      "aufgezogenen Rahmen wählst du mehrere aus und verschiebst sie gemeinsam. Entf entfernt sie vom Blatt.",
  },
  {
    ziel: "uebersicht-blatt",
    nur: "telefon",
    titel: "Zelle antippen",
    text: "Tippe auf eine Zelle. Eine leere füllst du mit einem Zeichen oder Text, eine belegte kannst du ändern.",
  },
  {
    ziel: "uebersicht-telefon",
    nur: "telefon",
    titel: "Was möchtest du tun?",
    text: "Hier unten steht, was ausgewählt ist, und die passenden Knöpfe dazu.",
  },
  {
    ziel: "uebersicht-verlauf",
    nur: "pc",
    titel: "Rückgängig",
    text: "Jeder Schritt lässt sich zurücknehmen, auch mit Strg + Z.",
  },
  {
    ziel: "uebersicht-einstellungen",
    nur: "pc",
    titel: "Blatt einstellen",
    text:
      "Hier stellst du Überschrift, Format, Zeilen und Spalten ein, passend zu den Fächern in deinem Koffer. " +
      "Darunter folgen Eigentümer und Logo. Ist eine Zelle ausgewählt, stehen ihre Einstellungen ganz oben.",
  },
  {
    ziel: "uebersicht-koffer",
    titel: "Mehrere Koffer",
    text: "Jeder Koffer bekommt ein eigenes Blatt. Die Nummern „Koffer 1 von 3“ zählt das Programm selbst.",
  },
  {
    ziel: "uebersicht-ansicht",
    titel: "Seitliche Beschriftungen",
    text: "Unter „Beschriftungen“ legst du Größe und Anzahl der Schilder für die Kofferseiten fest.",
  },
  {
    ziel: "uebersicht-export",
    nur: "pc",
    titel: "Exportieren",
    text:
      "Erstellt Blätter und Beschriftungen als getrennte PDF-Dateien in einem neuen Ordner. Mit „Übersicht " +
      "speichern…“ sicherst du deine Arbeit, damit du später weitermachen kannst.",
  },
  {
    ziel: "uebersicht-dateien",
    nur: "telefon",
    titel: "Menü",
    text:
      "Im Menü fügst du Projekte hinzu, stellst das Blatt ein, speicherst die Übersicht und exportierst Blätter " +
      "und Beschriftungen als PDF.",
  },
];

const EINSTELLUNGEN_SCHRITTE: TourSchritt[] = [
  {
    ziel: "einstellungen-groesse",
    dialog: "einstellungen",
    titel: "1. Größe festlegen",
    text:
      "Hier legst du Höhe und Breite der Zeichen fest – getrennt für S2 und S1 – sowie Beschnittzugabe und " +
      "Sicherheitsabstand für die Druckerei. Darunter siehst du die Dateigröße inklusive Beschnitt und das " +
      "fertige Endformat.",
  },
  {
    ziel: "einstellungen-reiter",
    dialog: "einstellungen",
    titel: "2. Text, Linien und Export",
    text:
      "„Text & Linien“ enthält Schrift, Abstände und Linienstärken. Unter „Export“ stehen die Vorgaben für PDF, " +
      "PNG und die Spiele. Änderungen werden sofort gespeichert.",
  },
  {
    ziel: "einstellungen-vorschau",
    dialog: "einstellungen",
    titel: "3. Live-Vorschau",
    text:
      "Jede Änderung siehst du hier sofort. Der Knopf darunter öffnet das Maßblatt: das Zeichen in " +
      "Originalgröße mit allen Maßen, zoombar.",
  },
];

const EXPORT_SCHRITTE: TourSchritt[] = [
  {
    ziel: "export-dialog",
    dialog: "export",
    titel: "1. Exportieren",
    text:
      "Erzeugt PDF-Einzelzeichen (für Druckereien), einen PDF-Schnittbogen auf A4 oder PNG-Dateien (mit transparentem oder weißem Hintergrund). " +
      "Hinweise zum Export stehen zusätzlich in der Datei „Hinweise.txt“.",
  },
  {
    ziel: "massblatt",
    dialog: "massblatt",
    titel: "2. Maßblatt zur Kontrolle",
    text:
      "Die erste Seite jedes Exports ist ein Maßblatt: ein Zeichen in Originalgröße mit Beschnitt-, Schnitt- " +
      "und Sicherheitslinien, Bemaßung und einem 100-mm-Kontrollmaß. Damit prüfst du nach dem Drucken, ob " +
      "die Größe stimmt, und klärst sie schnell mit der Druckerei.",
  },
];

const SPIELE_SCHRITTE: TourSchritt[] = ([
  { ...SPIEL_ART, titel: "1. Dein Spiel" },
  { ...SPIEL_ANZAHL, titel: "2. Anzahl Zeichen" },
  { ...SPIEL_WAEHLEN, titel: "3. Zeichen wählen" },
  { ...SPIEL_AUSWAHL, titel: "4. Auswahl und Reihenfolge" },
  {
    ...SPIEL_SETS,
    titel: "5. Zeichen-Sets",
    text: `${SPIEL_SETS.text} Mit „Offenes Projekt“ in der Liste übst du mit den Zeichen deines Projekts.`,
  },
  { ...SPIEL_ZUFALL, titel: "6. Zufällig und Mischen" },
  { ...SPIEL_VORSCHAU, titel: "7. Vorschau der Druckbögen" },
  {
    ziel: "spiel-drucken",
    titel: "8. Drucken",
    text:
      "Erstellt das PDF. Dazu wird eine Sitzungsdatei gespeichert, mit der sich das Spiel später genauso " +
      "wieder erzeugen lässt.",
  },
] satisfies TourSchritt[]).map((s) => ({ ...s, dialog: "spiel" }));

/** Tour eines Online-Spiels: Zeichen waehlen, Online-Schritte, Uebersicht der Spielsitzungen. */
function onlineTour(spielart: Spielart, schritte: OnlineSchritt[]): TourSchritt[] {
  return [
    { ...SPIEL_WAEHLEN, spielart, titel: "Zeichen wählen" },
    ...schritte.map(({ kurz, ...s }) => ({ ...s, titel: kurz })),
    { ...SPIEL_SITZUNGEN, spielart, titel: "Spielsitzungen" },
  ].map((s, i) => ({ ...s, dialog: "spiel", titel: `${i + 1}. ${s.titel}` }));
}

/** Touren einer App (Reihenfolge wie im ?-Menue): Name und Schritte. */
export type Touren = Partial<Record<TourBereich, { name: string; schritte: TourSchritt[] }>>;

export const TOUREN: Touren = {
  startseite: { name: "Startseite", schritte: STARTSEITE_SCHRITTE },
  projekt: { name: "Projekt und Zeichen", schritte: PROJEKT_SCHRITTE },
  uebersicht: { name: "Sortierkoffer beschriften", schritte: UEBERSICHT_SCHRITTE },
  einstellungen: { name: "Einstellungen", schritte: EINSTELLUNGEN_SCHRITTE },
  export: { name: "Export", schritte: EXPORT_SCHRITTE },
  spiele: { name: "Spiele drucken", schritte: SPIELE_SCHRITTE },
  "online-bingo": { name: "Online-Bingo", schritte: onlineTour("bingo", BINGO_ONLINE) },
  "online-memory": { name: "Online-Memory", schritte: onlineTour("memory", MEMORY_ONLINE) },
  "online-schiffe": { name: "Schiffe versenken online", schritte: onlineTour("quiz", SCHIFFE_ONLINE) },
};

// Spiele-Server: Der Spiele-Dialog ist dort die ganze Seite ----------------------------------

const SERVER_STARTSEITE_SCHRITTE: TourSchritt[] = [
  {
    ziel: null,
    startseite: true,
    titel: "Willkommen!",
    text:
      "Hier erstellst du Lernspiele mit taktischen Zeichen – als PDF zum Ausdrucken oder online am Handy. " +
      "Jeder Bereich zeigt dir beim ersten Öffnen kurz, wie er funktioniert.",
  },
  {
    ziel: "startseite",
    startseite: true,
    titel: "Was möchtest du machen?",
    text:
      "Oben druckst du Bingo, Memory und Schiffe versenken. Darunter startest du Online-Spiele. Unter " +
      "„Spielsitzungen“ findest du laufende Online-Spiele wieder.",
  },
  HILFE_SCHRITT,
];

const SERVER_SPIELE_SCHRITTE: TourSchritt[] = ([
  { ...SPIEL_ART, titel: "1. Dein Spiel" },
  {
    ...SPIEL_ANZAHL,
    titel: "2. Anzahl und Druckoptionen",
    text:
      `${SPIEL_ANZAHL.text} Bei Memory stellst du hier auch Kartengröße und Seitenrand ein, bei allen Spielen die ` +
      "Schrift der Namen. „Standardwerte“ setzt die Werte dieses Spiels zurück.",
  },
  { ...SPIEL_WAEHLEN, titel: "3. Zeichen wählen" },
  { ...SPIEL_AUSWAHL, titel: "4. Auswahl und Reihenfolge" },
  {
    ...SPIEL_SETS,
    titel: "5. Zeichen-Sets",
    text: `${SPIEL_SETS.text} Sets gelten für alle mit dem Zugangscode.`,
  },
  { ...SPIEL_ZUFALL, titel: "6. Zufällig und Mischen" },
  { ...SPIEL_VORSCHAU, titel: "7. Vorschau der Druckbögen" },
  {
    ziel: "spiel-drucken",
    titel: "8. Drucken",
    text: "Erstellt das PDF zum Herunterladen. Beim Bingo gibt es dazu Ziehkarten und eine Kontrollliste.",
  },
  {
    ziel: "zur-startseite",
    titel: "9. Zurück zur Startseite",
    text: "Mit diesem Knopf kommst du jederzeit zurück. Deine Auswahl bleibt dabei erhalten.",
  },
] satisfies TourSchritt[]).map((s) => ({ ...s, startseite: false }));

/** Online-Tour fuer die Spieleseite: wie `onlineTour`, aber ohne Dialog. */
function serverOnlineTour(spielart: Spielart, schritte: OnlineSchritt[]): TourSchritt[] {
  return onlineTour(spielart, schritte).map((s) => ({ ...s, dialog: undefined, startseite: false }));
}

export const SPIELE_SERVER_TOUREN: Touren = {
  startseite: { name: "Startseite", schritte: SERVER_STARTSEITE_SCHRITTE },
  spiele: { name: "Spiele drucken", schritte: SERVER_SPIELE_SCHRITTE },
  "online-bingo": { name: "Online-Bingo", schritte: serverOnlineTour("bingo", BINGO_ONLINE) },
  "online-memory": { name: "Online-Memory", schritte: serverOnlineTour("memory", MEMORY_ONLINE) },
  "online-schiffe": { name: "Schiffe versenken online", schritte: serverOnlineTour("quiz", SCHIFFE_ONLINE) },
};
