# PC-App (Windows)

Zurück zur [Übersicht](README.md).

## Installieren

1. Unter [Releases](../../../../releases) die neueste Version herunterladen:
   - **`…_portable.zip`** (empfohlen): entpacken, fertig. Keine Installation, läuft auch vom
     USB-Stick.
   - **`…-setup.exe`** (Installer, nur bei einem Teil der Versionen): nur nötig, wenn die App
     nicht startet, weil Microsoft WebView2 fehlt. Der Installer richtet es mit ein.
2. `TaktischeZeichenDruckgenerator.exe` starten. Warnt Windows („Der Computer wurde durch Windows
   geschützt“), über „Weitere Informationen“ → „Trotzdem ausführen“ starten. Die App ist nicht
   digital signiert.
3. Deine Vorlagen in den Ordner **`Taktische_Zeichen_Grafikvorlagen`** neben der EXE legen
   oder in der App über **„Vorlagenordner…“** einen anderen Ordner wählen. Details:
   [Vorlagen, Schriften und Druckqualität](vorlagen-und-druck.md).

Systemvoraussetzung: Windows 10 oder 11 (64 Bit).

Jeder Bereich hat eine eigene kurze **Tour**. Sie startet, wenn du den Bereich zum ersten Mal
öffnest: Startseite, Projekt und Zeichen, Sortierkoffer beschriften, Einstellungen, Export und
Spiele drucken. Mit „Tour beenden“ oder Escape brichst du sie ab; sie startet dann nicht noch einmal von selbst. Über das
**?-Menü** rufst du jede Tour einzeln wieder auf, in den Dialogen über das **?** oben rechts.

Die Touren zeigen jede Stelle mit Inhalt: Ist das Projekt leer, legen sie vorübergehend
Beispielzeichen aus dem Vorlagenordner hinein (bei leerem Ordner einfache geometrische Formen als
eigene Kategorie). Danach ist alles wieder wie vorher.

## Startseite

Nach dem Start fragt die App: **„Was möchtest du machen?“**

<p align="center">
  <img src="../bilder/startseite.png" alt="Startseite mit Karten für Zeichen und Spiele (Web-App)" width="900">
</p>

- **Neues Projekt** öffnet die leere Arbeitsansicht mit Vorlagen, Projekt und Vorschau. Sind schon
  Zeichen im Projekt, fragt die App vorher nach.
- **Projekt fortsetzen** erscheint, wenn schon Zeichen im Projekt sind, und führt dorthin zurück.
- **Projekt öffnen** lädt eine gespeicherte Projektdatei.
- **Sortierkoffer beschriften** erstellt Übersichtsblätter und seitliche Beschriftungen für deine
  Koffer, siehe [Sortierkoffer beschriften](#sortierkoffer-beschriften).
- **Bingo**, **Memory** und **Schiffe versenken** öffnen direkt das gewählte Spiel.

Das Bild zeigt die Web-App. Dort gibt es zusätzlich **Online spielen**, in der PC-App dafür
„Vorlagenordner…“ und „Ausgabeordner“. Aus der Arbeitsansicht führt der Knopf **„Startseite“** oben
links zurück; das Projekt bleibt dabei geöffnet.

## Zeichen drucken in fünf Schritten

<p align="center">
  <img src="../bilder/app_hauptansicht.png" alt="Hauptfenster mit Kategorien, Vorlagen, Projekt und Vorschau" width="900">
</p>

1. **Vorlage wählen:** Links eine Kategorie (Ordner) öffnen oder oben suchen. Ein Klick auf eine
   Vorlage zeigt das fertige Zeichen in der **Vorschau**.
2. **Layout wählen:** oben **S2** (Einzelschild) oder **S1** (Doppelschild mit Schreiblinien).
3. **Text festlegen:** Beschriftungs-Modus wählen (z. B. „OV + Stärke“ oder „Ruf“), Text
   eingeben, Anzahl der Kopien setzen.
4. **Hinzufügen:** Erst „Hinzufügen“ legt das Zeichen ins **Projekt**. Dasselbe Zeichen darf
   mehrfach mit unterschiedlichem Text im Projekt stehen.
5. **Exportieren:** Format wählen und exportieren (siehe unten).

**Mehrere Zeichen auf einmal hinzufügen:** Hake die gewünschten Vorlagen oben links auf der Kachel an
und klicke unten auf **„… hinzufügen“**. Strg + Klick auf eine Kachel hakt sie ebenfalls an,
Umschalt + Klick alle Vorlagen dazwischen. Die Auswahl bleibt erhalten, wenn du die Kategorie wechselst
oder suchst. Die Zeichen kommen mit dem Standard-Modus und Anzahl 1 ins Projekt. **„Alle hinzufügen“**
nimmt alle gerade angezeigten Vorlagen.

**Viele Zeichen auf einmal ändern:** Im Projekt mit den Checkboxen einzelne Zeichen, ganze
Kategorien oder alles auswählen und Modus, Text, Anzahl oder „Max. Grafikgröße abweichend“ gemeinsam
ändern. Haben die ausgewählten Zeichen verschiedene Grafikgrößen, steht dort „(unterschiedlich)“; ein
Klick auf das Kästchen legt eine gemeinsame Größe für alle fest, ein weiterer entfernt die Abweichung.

<p align="center">
  <img src="../bilder/app_mehrfachauswahl.png" alt="Mehrfachauswahl im Projekt" width="760">
</p>

**Hinweise beachten:** Probleme werden im Projekt markiert, z. B. nicht lesbare Vorlage, Text zu
lang, fehlende Schrift oder zu geringe Bildauflösung (unter 300 DPI).

### Beschriftungs-Modi

| Modus | Ergebnis |
|---|---|
| OV + Stärke | „OV: Musterstadt“ und darunter die Stärkemeldung |
| Ort + Stärke | „Ort: Beispielhausen“ und Stärkemeldung |
| Schreiblinie + Stärke | Linie zum Beschriften und Stärkemeldung |
| Schreiblinie oder Freitext | beliebiger Text oder eine leere Linie |
| Ruf | „Ruf: Heros Musterstadt 22/52“ |
| Dateiname | Name der Vorlagendatei als Text |
| Nur Grafik | ohne Text |

Dazu gibt es **Blanko-Zeichen** ohne Grafik (leeres Schild oder Doppelschild nur mit
Schreiblinien).

<p align="center">
  <img src="../bilder/beispiele_s1.png" alt="Doppelschilder (S1) mit Schreiblinien und Stärke-Feld" width="760">
</p>

## Exportieren

| Format | Wofür |
|---|---|
| **PDF – Einzelzeichen** | eine Seite je Zeichen mit Beschnittzugabe, für die Druckerei |
| **PDF – Schnittbogen** | Zeichen in Endgröße auf DIN A4, zum Selbstdrucken und Ausschneiden |
| **PNG – Einzeldateien** | ein Bild je Zeichen, z. B. für Dokumente (Standard 300 DPI) |

Bei **PNG** wählst du direkt im Exportdialog den Hintergrund: **Transparent** (zum
Weiterverwenden, z. B. in Dokumenten) oder **Weiß** (wenn ein Programm oder Druckdienst
transparente Bereiche falsch darstellt). Die Auswahl wird für den nächsten Export gemerkt und steht
auch in den Einstellungen. Das Maßblatt ist immer weiß.

Optional: Schnittlinien einzeichnen, große Projekte auf mehrere PDF-Dateien aufteilen.

<p align="center">
  <img src="../bilder/schnittbogen.png" alt="Schnittbogen auf DIN A4" width="640">
</p>

Jeder Export landet in einem eigenen Unterordner mit Datum und Uhrzeit im Ausgabeordner
(Knopf **„Ausgabeordner“**). Dort liegen auch:

- `Hinweise.txt`, falls es Hinweise gab (z. B. zu lange Texte, Auflösung unter 300 DPI),
- die Projektdatei `*.tzdg.json`. Über **„Projekt öffnen…“** lässt sich das Projekt später wieder
  laden. Dateien aus älteren Versionen (dort „Session“ genannt) funktionieren weiterhin.

Zum Drucken bitte [Richtig drucken](vorlagen-und-druck.md#richtig-drucken) beachten
(tatsächliche Größe, Maßblatt).

## Sortierkoffer beschriften

Für jeden Koffer mit fertigen Zeichen entsteht ein **Übersichtsblatt**, das zeigt, welches Zeichen in
welchem Fach liegt. Dazu gibt es passende **Beschriftungen** für die Seiten der Koffer. Beides ist
unabhängig von den PDF-Dateien der Zeichen selbst.

<p align="center">
  <img src="../bilder/sortierkoffer.png" alt="Bereich Sortierkoffer beschriften mit Zeichenliste, Übersichtsblatt und Einstellungen" width="900">
</p>

### Übersichtsblatt anlegen

1. Auf der Startseite **„Sortierkoffer beschriften“** wählen.
2. **„Projekte…“**: ein oder mehrere gespeicherte Projekte hinzufügen. In der PC-App wählst du die
   Projektdateien (`*.tzdg.json`) aus deinen Exportordnern oder ziehst sie ins Fenster. Jedes Projekt
   behält seine eigenen Druckeinstellungen, S1 und S2 dürfen gemischt sein.
3. Rechts unter **„Blatt“** Überschrift, Format (DIN A4, A5 oder A6, hoch oder quer), Spalten und
   Zeilen so einstellen, dass sie zu den Fächern passen. „Format und Raster für alle übernehmen“
   überträgt das auf alle Koffer.
4. Zeichen aus der Liste auf das Blatt ziehen. Oder eine Zelle anklicken und beim Zeichen
   **„Einsetzen“** wählen. **„Automatisch füllen…“** setzt alle noch nicht platzierten Zeichen der
   Reihe nach ein.
5. Weitere Koffer mit **„+ Koffer“** anlegen. Die Nummer „Koffer 1 von 3“ zählt automatisch, du kannst
   sie je Koffer überschreiben. Unter „Bezeichnung“ lässt sich „Koffer“ auf „Box“ umstellen.
   „Duplizieren“ kopiert ein Blatt samt Zeichen, ◀ und ▶ ändern die Reihenfolge.

### Zeichen anordnen

- **Nacheinander einsetzen:** Nach jedem Einsetzen ist die nächste freie Zelle darunter ausgewählt, am
  Spaltenende geht es oben in der nächsten Spalte weiter. Unter „Nach dem Einsetzen weiter“ stellst du
  auf „nach oben“ oder „nach rechts“ um.
- **Mit der Tastatur:** Namen ins Suchfeld tippen, **Enter** setzt den grün umrandeten Treffer ein. Das
  Suchfeld ist danach wieder leer und bereit.
- **Mehrere auf einmal:** Zeichen in der Liste anklicken (Umschalt + Klick wählt einen Bereich), dann
  „… Zeichen einsetzen“ oder alle zusammen auf das Blatt ziehen. Sie kommen in der Reihenfolge des
  Anklickens in die nächsten freien Zellen.
- **Zeichen finden:** Ein Klick auf „✓ 1× in Koffer 1“ in der Liste zeigt das Zeichen auf dem Blatt.
- **Verschieben:** Zeichen an die neue Stelle ziehen. Ist sie belegt, tauschen beide den Platz.
- **Mehrere Zeichen:** mit Strg anklicken, mit der Maus einen Rahmen aufziehen oder „Mehrere wählen“
  einschalten. Dort gibt es auch **„Alle auswählen“** (Strg + A) und **„Alle abwählen“** (Esc).
  Danach eines davon ziehen, alle bewegen sich mit.
- **Entfernen:** Entf drücken oder das Zeichen zurück in die Liste ziehen.
- **S1-Doppelschilder** brauchen zwei Zellen nebeneinander. Ist der Nachbar belegt, fragt die App, ob
  er in die nächste freie Zelle rücken oder vom Blatt soll. Ein gerücktes Zeichen ist kurz orange
  umrandet.
- **Mehrfach einsetzen** ist erlaubt. In der Liste steht, wie oft und in welchem Koffer ein Zeichen
  schon liegt.
- **Verbinden** macht aus mehreren Zellen eine große, **Trennen** macht das rückgängig.
- **Text:** In eine leere Zelle kannst du freien Text schreiben, unter ein Zeichen eine Beschriftung.
  Schrift, Größe und Farbe sind einstellbar.
- **Darstellung:** „nur Grafik“ oder „wie exportiert“ mit Text und Schreiblinien. Standard ist „nur
  Grafik“ für S2-Zeichen und „wie exportiert“ für S1-Doppelzeichen. Beides lässt sich für das ganze
  Blatt oder einzelne Zellen ändern.
- **Dateiname:** Mit der Darstellung „Dateiname“ steht der Name der Grafikdatei als Text unter dem
  Zeichen. Du kannst ihn je Zelle ändern. Eigener Text bleibt erhalten, wenn du die Darstellung für
  das ganze Blatt umstellst.
- **Zoomen und verschieben:** Strg + Mausrad, die Knöpfe „−“ und „+“ oder die Tasten + und − zoomen,
  „Einpassen“ (Taste 0) zeigt wieder das ganze Blatt. Verschieben kannst du es mit gedrückter mittlerer
  Maustaste, mit Leertaste + Ziehen oder durch Ziehen am Blattrand. Am Telefon zoomst du mit zwei
  Fingern und schiebst mit einem. Die Vorschau beim Export lässt sich genauso bedienen.
- **„Rückgängig“** nimmt bis zu 80 Schritte zurück.

**Liste aufräumen:** Mit „✕“ blendest du ein nicht platziertes Zeichen aus, mit „Nicht platzierte
ausblenden“ alle, die gerade in der Liste stehen. „… ausgeblendet“ zeigt sie wieder an, dort holst du sie
zurück. Das gespeicherte Projekt ändert sich dadurch nicht, und „Automatisch füllen…“ lässt ausgeblendete
Zeichen weg.

Zeichen, die in keinem Projekt sind, ergänzt du mit **„+ Vorlagen“** und entfernst sie mit „✕“ wieder. Entfernst du ein Projekt,
bleiben seine platzierten Zeichen auf dem Blatt.

### Seitliche Beschriftungen

Unter **„Beschriftungen“** legst du Breite, Höhe, Stückzahl je Koffer, Abstand und Schriftgröße fest.
Gedruckt werden sie mit Schnittrand auf DIN A4. Überschrift und Nummer kommen vom Übersichtsblatt.
Nummer, Eigentümer und Logo sind freiwillig und lassen sich für Blätter und Beschriftungen getrennt
ausblenden. Mit **„Aufteilung“** wählst du für alle Beschriftungen, ob das Logo links oder rechts und der
Text links oder zentriert steht. Das geht mit und ohne Nummer. Als Logo eignet sich am besten eine SVG-Datei, bei Bildern gelten mindestens **300 DPI**.

### Exportieren und später weiterarbeiten

**„Exportieren…“** legt bei jedem Export einen neuen Ordner an, mit getrennten PDF-Dateien für
Blätter und Beschriftungen und der Übersichtsdatei `*.tzdg-uebersicht.json`. Über **„Übersicht
öffnen…“** lädst du sie später wieder und arbeitest weiter. **„Übersicht speichern…“** (Strg + S) sichert den Stand ohne
Export. Oben neben dem Titel stehen der Name und ob es ungespeicherte Änderungen gibt. In der Web-App liegen
Übersichten auf dem Server, siehe [Übersichten auf dem Server](web-app.md#übersichten-auf-dem-server).

Hast du schon eine Übersicht bearbeitet, fragt die App beim Öffnen von der Startseite aus, ob du sie
fortsetzen, eine andere öffnen oder eine neue beginnen möchtest.

Die Übersichtsdatei enthält alle Einstellungen, aber **nicht die Grafiken** der Zeichen. Die App sucht
sie zuerst am bisherigen Ort, dann über Kategorie und Name im Vorlagenordner. Findet sie eine Grafik
nicht, ist die Zelle rot umrandet und zeigt **„Grafik fehlt. Bitte prüfen!“** mit dem Dateinamen.
Exportieren geht trotzdem, nach einem Hinweis.

## Einstellungen

Knopf **„Einstellungen“**, mit Live-Vorschau. Drei Reiter:

<p align="center">
  <img src="../bilder/app_einstellungen.png" alt="Einstellungen mit Live-Vorschau" width="760">
</p>

- **Größe & Layout:** Maße von S2 und S1, Beschnitt, Sicherheitsabstand, Aufteilung S1
- **Text & Linien:** Schrift, Schriftgröße (wächst auf Wunsch mit der Zeichengröße),
  Schreiblinien
- **Export:** PNG-Auflösung und -Hintergrund, Ränder des Schnittbogens, Schnittlinien,
  Druckhinweis

Unter der Vorschau öffnet ein Knopf das **Maßblatt** zum Zoomen. „Werkseinstellungen“ setzt
alles zurück.

## Spiele für die Ausbildung

Auf der Startseite **Bingo**, **Memory** oder **Schiffe versenken** wählen, um Druckbögen zu
erstellen. Ein anderes Spiel wählst du nach dem Schließen wieder auf der Startseite. Zeichen auswählen
(auch zufällig aus angekreuzten Ordnern), Namen auf den Karten korrigieren, Bögen in der
Vorschau prüfen, als PDF ausgeben. Die Bedienung ist dieselbe wie in der
[Spiele-App](spiele-app.md#spiele-drucken). Online-Bingo gibt es nur in Web-App und Spiele-App.

### Zeichen-Sets und Projekte

- **Mit den Zeichen eines Projekts üben:** Öffne das Projekt und dann das Spiel. In der Liste „Set laden“
  steht **„Offenes Projekt“**. Übernommen werden nur die Zeichen, jedes einmal. Layout, Texte und Kopien spielen
  keine Rolle.
- **Auswahl aufheben:** „Als Set speichern…“ und „Sets verwalten…“ funktionieren wie in der
  [Spiele-App](spiele-app.md#zeichen-sets), mit Import und Export als Datei.
- **Set als Grundlage für ein Projekt:** Exportiere das Set und öffne die Datei mit **„Projekt öffnen…“**. Die
  Zeichen kommen mit dem Standard-Modus und Anzahl 1 ins Projekt. Ist schon ein Projekt offen, kannst du es
  ersetzen oder ergänzen.
- **S2 aus S1:** Öffne das S1-Projekt, schalte oben auf **S2** um und speichere es unter neuem Namen. Prüfe
  danach die Texte, denn auf S2 ist weniger Platz.

Projekte und Sets anderer Rechner finden ihre Grafiken im eigenen Vorlagenordner wieder. Was fehlt, zeigt die
App als Liste; im Projekt sind diese Zeichen rot markiert.

## Tastatur

| Taste | Wirkung |
|---|---|
| F5 | Vorlagen neu einlesen |
| Esc | Dialog schließen |
| Alt + ↑/↓ | Karte in der Spiele-Auswahl verschieben |
| Strg + Z / Strg + Y | Sortierkoffer: Schritt zurücknehmen / wiederholen |
| Entf | Sortierkoffer: ausgewählte Zellen leeren |
| Pfeiltasten | Sortierkoffer: Auswahl auf dem Blatt bewegen |

## Dateien neben der EXE

| Pfad | Inhalt |
|---|---|
| `Taktische_Zeichen_Grafikvorlagen/` | Standard-Vorlagenordner |
| `Taktische_Zeichen_Ausgabe/` | Standard-Ausgabeordner |
| `fonts/` | zusätzliche Schriften (TTF/OTF), ohne Installation |
| `settings.json` | Einstellungen |
| `sets.json` | gespeicherte Zeichen-Sets |
| `Logs/` | Protokolle der letzten 30 Tage |

Ist der Ordner der EXE schreibgeschützt (z. B. unter `C:\Programme`), liegen `settings.json`,
`sets.json` und `Logs/` unter `%APPDATA%\io.github.hopeman876.taktische-zeichen-druckgenerator\`.
Beim ersten Start nach einem Update von v2.3.0 oder älter übernimmt die App vorhandene Daten aus dem
bisherigen Ordner. Schließe die alte Version vorher.

**Update:** neue ZIP entpacken und die oben genannten Ordner und Dateien aus der alten Version
übernehmen.
