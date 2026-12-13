// Schritte der Einfuehrungstour. `ziel` = Wert des Attributs data-tour im Layout.

/** Dialog, den die Tour fuer einen Schritt oeffnet (und danach wieder schliesst). */
export type TourDialog = "spiel";

export interface TourSchritt {
  ziel: string | null;
  titel: string;
  text: string;
  dialog?: TourDialog;
}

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
  {
    ziel: "spiel-art",
    dialog: "spiel",
    titel: "Spiele: Memory, Quiz oder Bingo",
    text:
      "Memory: je Zeichen zwei Karten zum Ausschneiden – eine mit der Grafik, eine mit dem Namen. " +
      "Quiz: A4 quer im „Schiffe versenken“-Stil (A1, B2 …) mit einer gleich angeordneten Lösungsseite. " +
      "Bingo: Spielerkarten mit ausgelosten Grafiken, Ziehkarten mit den Namen und eine Kontrollliste.",
  },
  {
    ziel: "spiel-anzahl",
    dialog: "spiel",
    titel: "Spiele: Anzahl Zeichen",
    text:
      "Gib vor, wie viele Zeichen das Spiel haben soll. Rechts siehst du, wie viele schon gewählt sind und " +
      "wie viele noch fehlen. Beim Quiz legst du zusätzlich die Spalten fest; die Zeilen ergeben sich daraus. " +
      "Beim Bingo wählst du Feldgröße, Joker, Anzahl der Spielerkarten und den Startwert der Auslosung.",
  },
  {
    ziel: "spiel-waehlen",
    dialog: "spiel",
    titel: "Spiele: Zeichen wählen",
    text:
      "Kategorie wählen oder suchen und die gewünschten Zeichen anklicken – gewählte Zeichen bekommen einen " +
      "Haken. Ein zweiter Klick entfernt sie wieder.",
  },
  {
    ziel: "spiel-auswahl",
    dialog: "spiel",
    titel: "Spiele: Auswahl und Reihenfolge",
    text:
      "Die gewählten Zeichen in Druckreihenfolge. Den Namen auf der Karte kannst du hier korrigieren. " +
      "Am Griff ⠿ ziehen oder mit ▲▼ (Alt + Pfeiltaste) verschieben, ✕ entfernt ein Zeichen.",
  },
  {
    ziel: "spiel-zufall",
    dialog: "spiel",
    titel: "Spiele: Zufällig und Mischen",
    text:
      "„Zufällig…“ wählt Zeichen aus Ordnern, die du ankreuzt – rein zufällig oder gleichmäßig über die " +
      "Ordner verteilt, als Ergänzung oder Ersatz der Auswahl. „Mischen“ bringt die Auswahl in eine " +
      "zufällige Reihenfolge, „Leeren“ entfernt alle Zeichen.",
  },
  {
    ziel: "spiel-vorschau",
    dialog: "spiel",
    titel: "Spiele: Vorschau der Druckbögen",
    text:
      "So werden die Bögen gedruckt – mit den Pfeilen blätterst du durch die Seiten, ein Klick vergrößert " +
      "eine Seite. Hinweise, z.B. zu langen Namen, stehen darunter.",
  },
  {
    ziel: "spiel-drucken",
    dialog: "spiel",
    titel: "Spiele: Drucken",
    text:
      "Erstellt ein PDF im Ausgabeordner. Dazu wird eine Sitzungsdatei gespeichert, mit der sich das " +
      "Spiel später genauso wieder erzeugen lässt.",
  },
  {
    ziel: "hilfe",
    titel: "Fertig!",
    text: "Über das ?-Menü erreichst du diese Tour und die Programminformationen jederzeit wieder. Viel Erfolg!",
  },
];
