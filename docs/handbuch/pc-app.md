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
öffnest: Startseite, Projekt und Zeichen, Einstellungen, Export und Spiele drucken. Mit „Tour
beenden“ oder Escape brichst du sie ab; sie startet dann nicht noch einmal von selbst. Über das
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
- **Memory**, **Schiffe versenken** und **Bingo** öffnen direkt das gewählte Spiel.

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

**Viele Zeichen auf einmal ändern:** Im Projekt mit den Checkboxen einzelne Zeichen, ganze
Kategorien oder alles auswählen und Modus, Text oder Anzahl gemeinsam ändern.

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

Knopf **„Spiele…“**: **Memory**, **Schiffe versenken** und **Bingo** als Druckbögen. Zeichen auswählen
(auch zufällig aus angekreuzten Ordnern), Namen auf den Karten korrigieren, Bögen in der
Vorschau prüfen, als PDF ausgeben. Die Bedienung ist dieselbe wie in der
[Spiele-App](spiele-app.md#spiele-drucken). Online-Bingo gibt es nur in Web-App und Spiele-App.

## Tastatur

| Taste | Wirkung |
|---|---|
| F5 | Vorlagen neu einlesen |
| Esc | Dialog schließen |
| Alt + ↑/↓ | Karte in der Spiele-Auswahl verschieben |

## Dateien neben der EXE

| Pfad | Inhalt |
|---|---|
| `Taktische_Zeichen_Grafikvorlagen/` | Standard-Vorlagenordner |
| `Taktische_Zeichen_Ausgabe/` | Standard-Ausgabeordner |
| `fonts/` | zusätzliche Schriften (TTF/OTF), ohne Installation |
| `settings.json` | Einstellungen |
| `Logs/` | Protokolle der letzten 30 Tage |

Ist der Ordner der EXE schreibgeschützt (z. B. unter `C:\Programme`), liegen `settings.json`
und `Logs/` unter `%APPDATA%\de.thw.taktische-zeichen-druckgenerator\`.

**Update:** neue ZIP entpacken und die oben genannten Ordner und Dateien aus der alten Version
übernehmen.
