<p align="center">
  <img src="docs/bilder/logo.png" alt="Logo" width="120">
</p>

<h1 align="center">Taktische Zeichen Druckgenerator</h1>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/Lizenz-GPLv3-blue.svg" alt="Lizenz: GPL v3"></a>
  <a href="../../releases"><img src="https://img.shields.io/badge/Version-2.4.12-green.svg" alt="Version 2.4.12"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-lightgrey.svg" alt="Windows 10 und 11">
</p>

<p align="center">
  Taktische Zeichen beschriften und druckfertig ausgeben – als Einzelzeichen für die Druckerei,
  als Schnittbogen zum Selbstdrucken oder als Bilddatei.<br>
  Kostenlos und quelloffen für Feuerwehr, THW, Rettungsdienst und alle anderen Hilfsorganisationen.
</p>

<table align="center">
  <tr>
    <th>💻 PC-App</th>
    <th>🌐 Web-App (Self-Hosting)</th>
    <th>🎲 Spiele-App (Self-Hosting)</th>
  </tr>
  <tr>
    <td>Windows 10/11, portabel ohne Installation</td>
    <td>Der Druckgenerator im Browser, als Docker-Container auf deiner NAS oder deinem Server – auch am Telefon</td>
    <td>Memory, Schiffe versenken und Bingo zum Drucken plus <b>Online-Bingo, Online-Schiffe-versenken und Online-Memory am Handy</b>, als eigenständiger Docker-Container</td>
  </tr>
  <tr>
    <td><a href="docs/handbuch/pc-app.md">Handbuch</a> · <a href="#download-und-start">Download</a></td>
    <td><a href="docs/handbuch/web-app.md">Handbuch</a> · <a href="docs/handbuch/betrieb.md">Einrichtung</a></td>
    <td><a href="docs/handbuch/spiele-app.md">Handbuch</a> · <a href="docs/handbuch/betrieb.md">Einrichtung</a></td>
  </tr>
</table>

> [!IMPORTANT]
> **Die taktischen Zeichen sind nicht im Download enthalten.** Das Programm beschriftet deine eigenen
> Vorlagen. Woher du eine kostenlose Sammlung bekommst, steht unter
> [Vorlagen sind nicht im Download enthalten](#wichtig-vorlagen-sind-nicht-im-download-enthalten).

<p align="center">
  <img src="docs/bilder/beispiele_s2.png" alt="Beispiele: MzKW mit OV und Stärke, GKW I mit Rufname, Bergungsgruppe mit Schreiblinie, HLF mit Ort und Stärke" width="900">
</p>

---

## Was ist das?

Der **Taktische Zeichen Druckgenerator** nimmt deine Sammlung taktischer Zeichen (SVG- oder
PNG-Dateien) und macht daraus fertige Schilder für die Lagekarte, die Einsatzleitung oder das
Fahrzeug: mit Beschriftung wie **OV-Name, Ort, Rufname oder Stärkemeldung**, in der gewünschten
Größe, mit Beschnittzugabe für die Druckerei – oder dicht gepackt auf einem A4-Bogen zum Ausschneiden.

Das Programm wurde für die ehrenamtliche und hauptamtliche Arbeit im **Zivil- und
Katastrophenschutz** entwickelt und ist **kostenlos** (GPL v3).

### Das Problem, das wir lösen

**Schluss mit mühsamem Zusammenbasteln in Word-Vorlagen!**

- **Keine Grafikkenntnisse nötig:** Vorlage anklicken, Text eingeben, exportieren
- **Druckerei-gerecht:** Größe, Beschnittzugabe und Sicherheitsabstand werden automatisch eingehalten
- **Stapelverarbeitung:** Dutzende Zeichen in einem Durchgang statt einzeln
- **Ideal für den Einsatzfall:** Vorbereitete PDF-Schnittbögen auf den Einsatz-PCs ablegen und bei
  Bedarf einfach ausdrucken und zuschneiden – vor Ort ist dafür kein Druckgenerator nötig

<p align="center">
  <img src="docs/bilder/app_hauptansicht.png" alt="Hauptfenster mit Kategorien, Vorlagen, Projekt und Vorschau" width="900">
</p>

## Wichtig: Vorlagen sind nicht im Download enthalten

Das Programm bringt **keine eigenen Zeichen** mit – du verwendest deine eigene Sammlung. Nach dem
Download ist der Vorlagenordner deshalb leer. Eine sehr umfangreiche, frei nutzbare Sammlung stellt
**Jonas Köritz** bereit:
[github.com/jonas-koeritz/Taktische-Zeichen](https://github.com/jonas-koeritz/Taktische-Zeichen)
(die fertigen Zeichen aus den [Releases](https://github.com/jonas-koeritz/Taktische-Zeichen/releases) sind
gemeinfrei, CC0 1.0; für den übrigen Inhalt des Repositorys gilt CC BY 4.0). Alle Beispielbilder auf dieser Seite sind damit
erstellt.

**So kommen die Zeichen ins Programm:** `release.zip` aus den [Releases](https://github.com/jonas-koeritz/Taktische-Zeichen/releases) herunterladen und die Grafiken in den Ordner
**`Taktische_Zeichen_Grafikvorlagen`** neben der EXE legen (jeder Unterordner wird zu einer Kategorie) –
oder in der App über **„Vorlagenordner…“** einen anderen Ordner wählen.

> **Tipp:** Die Zeichen dieser Sammlung verwenden die Schrift **Roboto Slab**. Installiere sie
> (kostenlos, z.B. über Google Fonts) oder lege die TTF-Datei in den Ordner `fonts` neben der EXE.
> Fehlt sie, warnt das Programm und verwendet eine Ersatzschrift – Beschriftungen wie „MTW“ wirken
> dann größer als vorgesehen.

Unterstützt werden **SVG**, **PNG** und **JPG**. Für den Druck sind SVG-Vorlagen ideal; bei
PNG/JPG meldet das Programm, wenn die Auflösung für die gewählte Größe unter **300 DPI** liegt
(Details: [Vorlagen, Schriften und Druckqualität](docs/handbuch/vorlagen-und-druck.md)).

## Was kann es?

**Startseite**
- Nach dem Start wählst du, was du machen möchtest: ein neues Projekt beginnen, ein Projekt öffnen oder ein Spiel

**Zeichen auswählen und beschriften**
- Vorlagen-Ordner mit beliebig vielen Kategorien und Unterordnern, Suche und zoombare Vorschaubilder
- Klick auf eine Vorlage zeigt das fertige Zeichen groß in der **Live-Vorschau** – erst „Hinzufügen“
  legt es ins Projekt
- Mehrere Vorlagen anhaken und gemeinsam hinzufügen
- Sieben Beschriftungs-Modi (siehe unten), Anzahl der Kopien pro Zeichen
- Dasselbe Zeichen mehrfach mit unterschiedlichem Text, z.B. für mehrere Ortsverbände

**Viele Zeichen auf einmal bearbeiten**
- Das Projekt ist nach Kategorien gruppiert; mit Checkboxen wählst du einzelne Zeichen, ganze
  Kategorien oder alles aus und änderst Modus, Text, Anzahl oder max. Grafikgröße
  für alle gemeinsam
- Probleme werden sofort markiert: Vorlage nicht lesbar, Text zu lang, Schrift fehlt,
  Bildauflösung zu gering

<p align="center">
  <img src="docs/bilder/app_mehrfachauswahl.png" alt="Mehrfachauswahl: alle THW-Fahrzeuge gemeinsam bearbeiten" width="760">
</p>

**Druckfertig ausgeben**
- **PDF – Einzelzeichen:** eine Seite pro Zeichen mit Beschnittzugabe – so, wie Druckereien es wollen
- **PDF – Schnittbogen:** alle Zeichen in Endgröße auf DIN A4, Hoch- oder Querformat wird
  automatisch gewählt – zum Selbstdrucken und Ausschneiden
- **PNG:** eine Bilddatei pro Zeichen (im Exportdialog wählbar: transparent oder weißer Hintergrund), z.B. für Dokumente
- Text und Grafiken bleiben im PDF **gestochen scharf** (Vektorgrafik), auch bei großen Zeichen
- Lange Texte werden automatisch umgebrochen und verkleinert (nie unter 8 pt); reicht der Platz,
  ist eine dritte Zeile möglich – ohne dass die Grafik kleiner wird

<p align="center">
  <img src="docs/bilder/schnittbogen.png" alt="Schnittbogen auf DIN A4" width="640">
</p>

**Sortierkoffer beschriften**
- **Übersichtsblatt** je Koffer (DIN A4 bis A6): zeigt, welches Zeichen in welchem Fach liegt, aus einem oder
  mehreren Projekten, S1 und S2 gemischt, per Drag & Drop angeordnet
- Passende **seitliche Beschriftungen** mit Nummer („Koffer 1 von 3“), Eigentümer und Logo

<p align="center">
  <img src="docs/bilder/sortierkoffer.png" alt="Übersichtsblatt für einen Sortierkoffer" width="900">
</p>

**Spiele für die Ausbildung**
- **Memory:** je Zeichen zwei Karten zum Ausschneiden – eine mit der Grafik, eine mit dem Namen
  (Bögen mit Grafik- und Textkarten wechseln sich ab)
- **Schiffe versenken:** A4 quer (Standard 32 Zeichen = 8 Spalten A–H × 4 Zeilen, bis zu 12 Spalten)
  mit Spalten- und Zeilenbeschriftung; je Seite ein Spielblatt und eine gleich angeordnete Lösungsseite,
  bei vielen Zeichen laufen die Zeilennummern auf den Folgeseiten weiter
- **Bingo:** Spielerkarten mit ausgelosten Grafiken (3 × 3 bis 5 × 5, Standard 5 × 5 mit Joker in der Mitte),
  Ziehkarten mit den Namen zum Ausschneiden und eine Kontrollliste für die Spielleitung; 5 × 5 liegt einzeln auf
  A4 hoch, 3 × 3 und 4 × 4 zu zweit auf A4 quer. Gleicher **Startwert** ergibt dieselben Karten (Nachdruck),
  „Neu würfeln“ lost neue aus
- Standardanzahl: Memory 40 Zeichen (mindestens 2 volle Bögen), Schiffe versenken 32, Bingo doppelt so viele wie Felder
  (5 × 5 mit Joker: 48); jeder Spiel-Export legt eine
  Sitzungsdatei `*.tzdg-spiel.json` ab (auch per `tzdg spiel` einlesbar)
- Zeichen aus dem Katalog wählen, Anzahl vorgeben (mit Hinweis bei zu wenigen oder zu vielen Zeichen),
  Namen auf den Karten korrigieren und die Druckbögen vor dem Drucken in der **Vorschau** prüfen
- **Zufällig auswählen:** Ordner ankreuzen, Anzahl vorgeben – rein zufällig oder gleichmäßig über die
  Ordner verteilt, als Ersatz oder Ergänzung der bisherigen Auswahl
- Reihenfolge der Karten **mischen** oder per Ziehen bzw. ▲▼ (Alt + Pfeiltaste) verschieben
- Kartengröße (Standard 50 mm, 20 Karten je A4-Seite) und Seitenrand sind einstellbar

**Einzel- und Doppelschilder**
- **S2 – Einzelschild:** Grafik oben, zwei Textzeilen darunter (Standard 45 × 47,5 mm)
- **S1 – Doppelschild:** links Grafik und Text, rechts Schreiblinien mit Stärke-Feld zum
  Beschriften mit Folienstift (Standard 90 × 47,5 mm)
- Größe, Ränder, Schrift und Aufteilung frei einstellbar – mit **Live-Vorschau**; die Schriftgröße
  wächst auf Wunsch automatisch mit der Zeichengröße

<p align="center">
  <img src="docs/bilder/beispiele_s1.png" alt="Doppelschilder (S1) mit Schreiblinien und Stärke-Feld" width="760">
</p>

<p align="center">
  <img src="docs/bilder/app_einstellungen.png" alt="Einstellungen mit Live-Vorschau" width="760">
</p>

### Die Beschriftungs-Modi

| Modus | Ergebnis |
|-------|----------|
| **OV + Stärke** | „OV: Musterstadt“ und darunter die Stärkemeldung `  /   /   / ___` |
| **Ort + Stärke** | „Ort: Beispielhausen“ und Stärkemeldung |
| **Schreiblinie + Stärke** | Linie zum Beschriften und Stärkemeldung |
| **Schreiblinie oder Freitext** | beliebiger Text – oder eine leere Linie zum Beschriften |
| **Ruf** | „Ruf: Heros Musterstadt 22/52“ |
| **Dateiname** | der Name der Vorlagendatei als Text |
| **Nur Grafik** | ohne Text, Grafik oben, mittig oder unten |

Dazu gibt es **Blanko-Zeichen** ohne Grafik, z.B. ein leeres Schild oder ein Doppelschild nur mit
Schreiblinien.

## Download und Start

1. Unter **[Releases](../../releases)**
   die neueste Version herunterladen:
   - **`…_portable.zip`** (empfohlen): entpacken, `TaktischeZeichenDruckgenerator.exe` starten –
     keine Installation, läuft auch vom USB-Stick
   - **`…-setup.exe`** (Installer, nur bei einem Teil der Versionen dabei): nötig, wenn das Programm
     nicht startet, weil auf dem Rechner Microsoft WebView2 fehlt – der Installer richtet es mit ein
2. Deine Vorlagen in den Ordner **`Taktische_Zeichen_Grafikvorlagen`** neben der EXE legen
   (jeder Unterordner wird zu einer Kategorie) – oder in der App einen anderen Ordner wählen.
   Die Zeichen sind **nicht** im Download enthalten, siehe
   [Vorlagen sind nicht im Download enthalten](#wichtig-vorlagen-sind-nicht-im-download-enthalten)
3. Jeder Bereich zeigt dir beim ersten Öffnen eine kurze **Tour**; du findest sie alle einzeln im
   **?-Menü**

**Systemvoraussetzungen:** Windows 10 oder 11 (64 Bit). Alles Weitere ist enthalten.

## Im Browser und auf der NAS (Docker)

Zusätzlich zur Windows-App gibt es zwei **Container**, z. B. für eine Synology-NAS mit
**Dockhand**. Beide sind unabhängig voneinander – du kannst einen oder beide betreiben:

| | Druckgenerator (Web) | Spiele-Server |
|---|---|---|
| Wofür | Zeichen drucken wie in der Desktop-App, im Browser; wahlweise mit Online-Bingo, Online-Schiffe-versenken und Online-Memory | Memory, Schiffe versenken und Bingo als PDF und **Online-Spiele am Handy** – eigenständig |
| Image | `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web` | `ghcr.io/hopeman876/taktische-zeichen-spiele` |
| Port | 18946 | 18947 |
| Vorlagen | dein kompletter Vorlagenordner | ein eigener, kleiner Ordner nur für die Spiele |
| Vorlage für Dockhand | [`deploy/druckgenerator/`](deploy/druckgenerator/) | [`deploy/spiele/`](deploy/spiele/) |

Für die NAS brauchst du nur den Ordner **[`deploy/`](deploy/)**: je Container eine `docker-compose.yml`
und eine `.env.example`, dazu **[`ordner-anlegen.sh`](deploy/ordner-anlegen.sh)** mit den Befehlen, die die
nötigen Ordner auf der NAS anlegen. Das `Dockerfile` im Hauptordner ist nur die Bauanleitung der Images und wird
für den Betrieb nicht gebraucht.

Einrichtung, Einstellungen, Updates und Datensicherung: **[Betrieb mit Docker](docs/handbuch/betrieb.md)**.
Bedienung: **[Web-App](docs/handbuch/web-app.md)** und **[Spiele-App](docs/handbuch/spiele-app.md)**
(inkl. Anleitung für Bingo-Teilnehmer).

> **Tipp:** Über **?-Menü → „Schriften prüfen …“** zeigt der Druckgenerator, welche Schriften deine
> Vorlagen brauchen und welche fehlen. Die Desktop-App kopiert auf Wunsch nur diese Schriftdateien in
> einen Ordner – z. B. für die NAS, statt des ganzen Windows-Schriftenordners.

## Häufige Fragen

**Wird ein weißer Hintergrund mitgedruckt?**
Nein. Das PDF hat keinen Hintergrund – auf farbigem Material bleibt der Untergrund sichtbar. Nur
weiße Flächen, die in der Vorlage selbst enthalten sind, werden als Teil der Grafik gedruckt (im
normalen Druck heißt Weiß „keine Farbe“).

**Wie drucke ich den Schnittbogen richtig?**
Im Druckdialog **„Tatsächliche Größe“ (100 %)** wählen, nicht „An Seite anpassen“ – sonst stimmen
die Maße nicht. Der Hinweis steht auch auf jedem Bogen.

**Wo finde ich meine Exporte?**
Über den Knopf **„Ausgabeordner“**. Jeder Export liegt in einem eigenen Unterordner mit Datum und
Uhrzeit. Gab es Hinweise (z.B. zu lange Texte), liegt dort zusätzlich eine `Hinweise.txt`.
Außerdem wird dort automatisch der Arbeitsstand als `*.tzdg.json` abgelegt; über **„Projekt öffnen…“**
lässt sich das Projekt später genauso wieder laden.

**Was ist das „Maßblatt“?**
Die erste Seite jedes PDFs (bei PNG die Datei `000_Massblatt.png`) zeigt ein Zeichen in
Originalgröße mit Beschnitt-, Schnitt- und Sicherheitslinien, Bemaßung und einem 100-mm-Kontrollmaß.
So lässt sich mit der Druckerei schnell klären, wie groß die Zeichen tatsächlich werden. In den
Einstellungen gibt es dieselbe Ansicht zoombar (Knopf unter der Live-Vorschau).

**Windows warnt beim ersten Start („Der Computer wurde durch Windows geschützt“)?**
Das Programm ist nicht digital signiert (das kostet Geld). Über „Weitere Informationen“ →
„Trotzdem ausführen“ lässt es sich starten.

## Lizenz und Kontakt

Copyright © 2025–2026 Ramon Hoffmann

Der Taktische Zeichen Druckgenerator ist freie Software unter der
**[GNU General Public License](LICENSE)**, Version 3 oder (nach deiner Wahl) jeder späteren Version –
kostenlos für alle Zwecke, auch kommerziell. Das Programm wird **ohne jede Gewährleistung**
bereitgestellt; Einzelheiten stehen in der Lizenz. Die
Lizenzen der verwendeten Komponenten liegen dem Programm bei
([Übersicht](THIRD-PARTY-LICENSES.md)).

Dies ist ein **unabhängiges, privates Projekt** und kein offizielles Angebot des THW, einer Feuerwehr oder einer
anderen Behörde oder Organisation. Genannte Organisationen sind nur Beispiele für den Anwenderkreis.

Fehler und Wünsche bitte als [Issue](../../issues)
melden. Falls du das Programm kommerziell einsetzt, freuen wir uns über eine kurze Mitteilung
(keine Pflicht), z.B. als [Issue](../../issues).

Ausführliche Anleitungen: **[Handbuch](docs/handbuch/README.md)** · Informationen für Entwickler: **[ENTWICKLUNG.md](ENTWICKLUNG.md)**
