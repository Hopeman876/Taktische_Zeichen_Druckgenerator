// Schritte der Einfuehrungstour. `ziel` = Wert des Attributs data-tour im Layout.

export interface TourSchritt {
  ziel: string | null;
  titel: string;
  text: string;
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
      "Hier druckst du ein Memory (je Zeichen eine Grafik- und eine Namenskarte) oder ein Quiz im " +
      "„Schiffe versenken“-Stil mit Lösungsseite. Zeichen aus dem Katalog wählen, Anzahl vorgeben, Namen " +
      "bei Bedarf korrigieren und die Druckbögen in der Vorschau prüfen. " +
      "Mit „Zufällig…“ wählt das Programm Zeichen aus angekreuzten Ordnern; „Mischen“ und Ziehen " +
      "ändern die Reihenfolge.",
  },
  {
    ziel: "hilfe",
    titel: "Fertig!",
    text: "Über das ?-Menü erreichst du diese Tour und die Programminformationen jederzeit wieder. Viel Erfolg!",
  },
];
