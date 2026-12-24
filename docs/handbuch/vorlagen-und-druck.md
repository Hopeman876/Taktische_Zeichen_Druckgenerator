# Vorlagen, Schriften und Druckqualität

Gilt für [PC-App](pc-app.md), [Web-App](web-app.md) und [Spiele-App](spiele-app.md).
Zurück zur [Übersicht](README.md).

## Vorlagen

Das Programm bringt **keine eigenen Zeichen** mit, es beschriftet deine Sammlung. Eine
umfangreiche, frei nutzbare Sammlung stellt Jonas Köritz bereit:
[github.com/jonas-koeritz/Taktische-Zeichen](https://github.com/jonas-koeritz/Taktische-Zeichen).
Nimm die fertigen Zeichen aus den
[Releases](https://github.com/jonas-koeritz/Taktische-Zeichen/releases) (`release.zip`), sie sind gemeinfrei
(CC0 1.0). Für den übrigen Inhalt des Repositorys gilt CC BY 4.0 (Namensnennung).

- **Formate:** SVG (empfohlen), PNG und JPG. SVG-Dateien, die nur ein eingebettetes PNG
  enthalten, werden wie PNG behandelt.
- **Ordnerstruktur:** Jeder Unterordner wird zu einer Kategorie, auch verschachtelt.
- **Leere Ränder** (weiß oder transparent) um die Grafik werden beim Laden automatisch
  abgeschnitten, damit alle Zeichen gleich groß wirken.
- Systemdateien der Synology-NAS (`@eaDir`, `SYNOFILE_THUMB_*`, `#recycle`) werden ausgeblendet.
- Nicht lesbare Vorlagen werden im Projekt rot markiert; solange sie im Projekt sind, ist der
  Export gesperrt.

Wo der Vorlagenordner liegt, hängt von der App ab:

| App | Vorlagenordner |
|---|---|
| PC-App | `Taktische_Zeichen_Grafikvorlagen` neben der EXE oder über „Vorlagenordner…“ gewählt |
| Web-App | `VORLAGEN_DIR` in der Container-Konfiguration (siehe [Betrieb](betrieb.md)) |
| Spiele-App | eigener `VORLAGEN_DIR`, sinnvollerweise nur mit den Zeichen für die Spiele |

## Mindestauflösung 300 DPI

Für den Druck sind **SVG-Vorlagen** ideal: Sie bleiben im PDF Vektorgrafik und sind in jeder
Größe scharf. Bei **PNG und JPG** hängt die Qualität von der Pixelzahl ab.

Das Programm rechnet für jedes Zeichen aus, mit wie viel DPI das Rasterbild in der **tatsächlich
gedruckten Größe der Grafik** ankommt (nach dem Abschneiden leerer Ränder). Liegt der Wert unter
**300 DPI**, erscheint der Hinweis

> Rasterbild hat nur ca. … DPI (empfohlen: mind. 300)

in der Vorschau, im Export-Dialog und in der `Hinweise.txt` des Exports. Der Export ist trotzdem
möglich, das Ergebnis kann aber unscharf oder pixelig aussehen.

**Faustregel:** benötigte Pixelbreite = Breite der Grafik in mm ÷ 25,4 × 300.
Beispiel: Eine Grafik, die 40 mm breit gedruckt wird, braucht mindestens
40 ÷ 25,4 × 300 ≈ **473 Pixel** Breite. Wird das Zeichen größer eingestellt, steigt der Bedarf
entsprechend.

Was tun bei dem Hinweis?

1. Wenn möglich die **SVG-Fassung** der Vorlage verwenden.
2. Sonst eine PNG/JPG mit höherer Auflösung besorgen (nicht einfach hochrechnen, das macht das
   Bild nicht schärfer).
3. Oder das Zeichen bzw. die Grafik kleiner einstellen.

**PNG-Export:** Die Auflösung der erzeugten PNG-Dateien stellst du in den Einstellungen
(Reiter „Export“) ein, Standard **300 DPI**, möglich sind 72 bis 1200 DPI. Für den Druck nicht
unter 300 DPI gehen.

## Schriften

Es gibt zwei Arten von Text:

- **Beschriftung** (OV, Ort, Ruf, Stärke …): Schrift wird in den Einstellungen gewählt.
- **Text in der Vorlage** (z. B. „MTW“ in einem Fahrzeugzeichen): Die Schrift ist in der
  SVG-Datei festgelegt und muss vorhanden sein. Die Sammlung von Jonas Köritz nutzt
  **Roboto Slab** (kostenlos, z. B. über Google Fonts).

Fehlt eine Schrift, wird eine Ersatzschrift verwendet und das Programm meldet das, z. B.
„Roboto Slab (ersetzt durch Arial)“. Das Zeichen sieht dann anders aus als vorgesehen.

**Schriften prüfen:** Über **?-Menü → „Schriften prüfen …“** (in der Spiele-App:
**Einstellungen → „Schriften prüfen…“**) zeigt das Programm jede Schrift, die in den Vorlagen
vorkommt, ob sie vorhanden ist und aus welcher Datei sie stammt.

| App | Woher kommen die Schriften? |
|---|---|
| PC-App | installierte Windows-Schriften und der Ordner `fonts` neben der EXE |
| Web-App, Spiele-App | nur `SCHRIFTEN_DIR` des Containers (siehe [Betrieb](betrieb.md#schriften)) |

## Richtig drucken

<p align="center">
  <img src="../bilder/schnittbogen.png" alt="Schnittbogen mit Druckhinweis" width="640">
</p>

- **Schnittbogen selbst drucken:** im Druckdialog **„Tatsächliche Größe“ (100 %)** wählen,
  nicht „An Seite anpassen“. Sonst stimmen die Maße nicht. Der Hinweis steht auch auf jedem
  Bogen.
- **Maßblatt:** Die erste Seite jedes PDFs (bei PNG die Datei `000_Massblatt.png`) zeigt ein
  Zeichen in Originalgröße mit Beschnitt-, Schnitt- und Sicherheitslinien und einem
  100-mm-Kontrollmaß. Nach dem Drucken nachmessen: Sind es nicht 100 mm, wurde skaliert.
- **Druckerei:** „PDF – Einzelzeichen“ liefert eine Seite je Zeichen mit Beschnittzugabe
  (Standard 2 mm). Das Maßblatt hilft bei der Abstimmung mit der Druckerei.
- **Kein Hintergrund:** Das PDF hat keinen weißen Hintergrund; auf farbigem Material bleibt der
  Untergrund sichtbar. Nur weiße Flächen, die in der Vorlage selbst enthalten sind, werden
  mitgedruckt.
- **Spiele:** Memory-, Schiffe-versenken- und Bingo-Bögen ebenfalls in tatsächlicher Größe drucken, damit
  die Karten die eingestellte Größe haben.
