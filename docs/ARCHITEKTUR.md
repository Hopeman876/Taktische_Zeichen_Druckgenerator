# Architektur

## Schichten

```
Svelte-Oberfläche (app/src)          Zustand: lib/store.svelte.ts, Typen: lib/types.ts
        │  lib/api.ts: invoke() (App)  (keine Fachlogik, keine Modus-Labels im Code)
        │  oder fetch()/SSE (Browser)
Tauri-Kommandos (app/src-tauri)       Einstellungen, Dateidialoge, Threads, Fortschritt
  bzw. Server (crates/tz-web,         Druckgenerator bzw. Spiele-Server; gemeinsame Bausteine
  crates/tz-spiele)                   (Anmeldung, Downloads, Pfadprüfung) in crates/tz-server
        │
tz-befehle (crates/tz-befehle)        gemeinsame Befehle beider Hüllen (Vorschau, Spiele, Einstellungen)
        │
tz-core (crates/tz-core)              gesamte Fachlogik, ohne GUI, testbar
  ├── config.rs     DruckConfig = Werkseinstellungen + Validierung (ersetzt DEFAULT_* + RuntimeConfig)
  ├── modus.rs      7 Modi, Labels, Platzhalter (Single Source of Truth, ersetzt modus_config.py)
  ├── katalog.rs    Vorlagenordner rekursiv einlesen, Blanko-Vorlagen
  ├── grafik.rs     Vorlage -> usvg-Baum + sichtbarer Inhalt (Trimmen weißer/transparenter Ränder)
  ├── fonts.rs      Schriftdatenbank, Fallback-Kette, Textmessung mit rustybuzz
  ├── compose.rs    Layout S2/S1, Text-Modi, Umbruch, Auto-Verkleinerung -> Overlay-SVG
  ├── export/
  │   ├── pdf.rs    svg2pdf-Chunks als Form-XObjects, Seiten mit pdf-writer
  │   ├── raster.rs PNG-Export, Vorschau, Miniaturen (resvg)
  │   └── bogen.rs  A4-Raster für Schnittbögen (Hoch-/Querformat automatisch)
  ├── schriftcheck.rs  Schriften-Check aller Vorlagen (fehlt/ersetzt/vorhanden, Dateien) und Export
  ├── spiel.rs      Spiele Memory, Quiz und Bingo: Karten, Seitenplan, PDF, Seitenvorschau
  ├── uebersicht.rs Übersichtsblätter und Beschriftungen für Sortierkoffer: Modell, Seiten, Export
  ├── bingo.rs      Bingo ohne Darstellung: Zufall mit Startwert, Auslosung der Karten, Gewinnprüfung
  └── job.rs        Export-Auftrag: parallel komponieren, Dateien schreiben, Bericht
```

## Datenfluss eines Zeichens

1. **Vorlage laden** (`grafik::lade`): SVG direkt mit usvg parsen. PNG/JPG wird in ein
   minimales SVG mit `<image>` verpackt. Pseudo-SVGs (PNG in SVG) funktionieren ohne
   Sonderfall. Ein Hilfsraster mit 1024 px ermittelt den sichtbaren Inhalt. Der Baum wird
   im `GrafikCache` (Pfad + Änderungszeit) gehalten.
2. **Komponieren** (`compose::compose`): Aus `DruckConfig` + `ZeichenSpec` (Vorlage, Modus,
   Text, Position) entstehen
   - die **Platzierung** der Grafik (Inhaltsbox -> Zielrechteck in mm) und
   - ein **Overlay-SVG** in Dateigröße (Text, Platzhalter-Linien, Schreiblinien, Schnittlinien).
3. **Ausgeben**:
   - PDF: Grafik und Overlay werden je einmal mit `svg2pdf::to_chunk` umgewandelt (parallel)
     und als XObject platziert. Die Grafik wird auf ihr Zielrechteck beschnitten, damit weiße
     Hintergrundflächen der Vorlage den Text nicht überdecken.
   - PNG/Vorschau: resvg rendert die Grafik in ein Teilbild (gleicher Zuschnitt) und das
     Overlay darüber.

Warum zwei Ebenen statt eines zusammengesetzten SVG? usvg verbietet Bilder in verschachtelten
SVG-Bildern. Vorlagen mit eingebetteten PNGs würden sonst leer bleiben. Außerdem lassen sich
die Grafiken so zwischen Kopien und Zeichen teilen.

## Layout-Regeln (aus v0.8.x übernommen)

- Bereiche: Datei (mit Beschnitt) ⊃ Schnitt (Endformat) ⊃ Inhalt (minus Sicherheitsabstand)
- Der Textblock reserviert **immer 2 Zeilen** am unteren Rand des Inhalts:
  `Ascender + Zeilenabstand + Descender + Abstand unten`
- Die Zeilen stehen linksbündig untereinander, der Block ist horizontal zentriert (an der längsten Zeile ausgerichtet)
- Einzeiliger Text steht in Zeile 2 (unten)
- Die Grafik sitzt oben und horizontal zentriert im Restbereich (`Höhe - Text - Abstand Grafik/Text`),
  höchstens `grafik_max_mm` groß (Zeichen-Wert vor `DruckConfig::grafik_max_mm`).
  Im Modus "Nur Grafik" nutzt sie den ganzen Inhalt, Position oben/mittig/unten
- Platzhalter: Stärke `     /      /      / ___` (Stellen konfigurierbar). Die Unterstriche sind
  echte Linien in Unterstrich-Position und -Stärke der Schrift
- Zu lange Texte werden ausgewogen auf 2 Zeilen umgebrochen (Trennung an Leerzeichen und
  Bindestrichen; gewählt wird die Trennstelle mit der schmalsten längeren Zeile) und in 0,5-pt-Schritten
  bis `min_schrift_pt` (mind. 8 pt) verkleinert. Passt es dann noch nicht: Hinweis `text_zu_lang`, Zeile im
  Auftrag rot, und – falls über dem Textblock Platz ist – `dritte_zeile_moeglich`. Mit `drei_zeilen` am
  Zeichen wird eine 3. Zeile oberhalb des Blocks gesetzt; die Grafik bleibt für 2 Zeilen eingepasst, und die
  Oberkante der 3. Zeile darf nicht über der Unterkante der platzierten Grafik liegen
- S1: links `links_prozent` % wie S2, rechts `anzahl_schreiblinien` Linien. Die oberste Linie ist
  optional die geometrische Stärke-Anzeige (3 Schrägstriche à 75° + Unterstrich 25 %)
- Schnittbogen: Zeichen in Endgröße, ohne Lücke, Raster zentriert, blaue Schnittkanten,
  optional grüne Inhaltslinien, Druckhinweis oben und unten

- Maßblatt (`export/massblatt.rs`): erste Seite jedes PDFs bzw. `000_Massblatt.png` beim PNG-Export.
  Das erste Zeichen des Auftrags wird mit eingezeichneten Linien (`schnittlinien: true`) in
  Originalgröße gesetzt, dazu Bemaßung, Legende und 100-mm-Kontrollmaß. A4 hoch, sonst quer, sonst
  so groß wie nötig. Dieselbe Seite liefert der Tauri-Befehl `massblatt_vorschau` (zoombar in der UI).
  Spiele (Memory/Quiz/Bingo) haben bewusst kein Maßblatt.

## Spiele (Memory, Quiz, Bingo)

`spiel.rs` baut auf denselben Kompositionen wie die Einzelzeichen auf. `spiel_config()` leitet aus der
`DruckConfig` eine Karten-Konfiguration ab (S2, quadratisch `spiel.karte_mm`, ohne Beschnitt, Seitenrand
`spiel.rand_mm`); das Raster berechnet `BogenLayout` (Standard 50 mm: 4 × 5 = 20 Zeichen je Seite).

Je Zeichen entsteht ein **Kartenpaar**:

| Spiel  | erste Karte                                  | zweite Karte                              |
|--------|----------------------------------------------|-------------------------------------------|
| Memory | „Nur Grafik“, ganze Karte                    | Name ohne Grafik, vertikal mittig         |
| Quiz   | Grafik oben, Platz für den Namen freigehalten | Grafik oben + Name (Modus „Dateiname“)    |

Dafür kennt `ComposeOptionen` zwei Schalter: `text_mittig` (Textkarte) und `textplatz_freihalten`
(Quizseite und Lösung zeigen die Grafik in gleicher Größe und Position).

Der **Seitenplan** (`plane_seiten`) teilt die Auswahl in Blöcke zu `pro_seite` Zeichen. Je Block gibt es zwei
Seiten, abwechselnd: Memory Grafikkarten → Textkarten, Quiz Quizseite → Lösungsseite. Beide Seiten eines
Blocks zeigen dasselbe Zeichen am selben Rasterplatz; es wird nicht gemischt. Memory-Karten haben blaue
Schnittkanten und den Druckhinweis, Quizseiten nicht (sie werden nicht zerschnitten). PDF
(`Spiel::pdf`) und Vorschau (`Spiel::vorschau_png`, `raster::rendere_seite`) nutzen dieselbe Platzierung.
Den Namen auf der Karte kann der Benutzer je Zeichen korrigieren (`SpielZeichen::name`, sonst Dateiname).

**Quiz-Raster:** A4 quer, Rand 10 mm, Beschriftungsband 12 mm; Spalten `spiel.quiz_spalten` (Standard 8, 1–12),
Zellbreite = (297 − 20 − 12) / Spalten, Zeilen je Seite begrenzt durch die Seitenhöhe. Weitere Zeilen laufen
auf Folgeseiten mit fortlaufenden Zeilennummern weiter (`quiz_beschriftung_svg`). Standardanzahl:
Memory 2 × Karten je Seite (40), Quiz Spalten × Zeilen je Seite (32). Jeder Export legt eine `SpielSession`
(`*.tzdg-spiel.json`) ab.

**Bingo** (`bingo.rs` + `spiel.rs`): `lose_karten` lost aus Startwert (`spiel.bingo_startwert`), Zeichenanzahl,
Feldgröße (`spiel.bingo_feld`, 3–5) und Joker (`spiel.bingo_joker`, nur ungerade Größen) `spiel.bingo_karten`
Spielerkarten aus. Der Zufallsgenerator ist bewusst ein eigener SplitMix64 statt einer Bibliothek: Derselbe
Startwert muss auch in späteren Versionen dieselben Karten ergeben (Nachdruck, später Online-Bingo). Je Karte
kommt kein Zeichen doppelt vor; gleiche Karten werden durch erneutes Losen vermieden, sonst gemeldet
(`HinweisArt::SpielKarten`, Position 0 = Spiel als Ganzes). `BingoKarte::gewonnen` prüft Reihe, Spalte und
Diagonalen (Joker zählt als getroffen). Seiten (`plane_bingo`): Spielerkarten → Ziehkarten (Textkarten wie Memory,
mit Schnittkanten) → Kontrollliste (Raster und Karten wie die Quiz-Lösung, ohne Beschriftung). `bingo_seite`:
5 × 5 einzeln auf A4 hoch (Felder 38 mm), 3 × 3 und 4 × 4 zu zweit auf A4 quer mit Schnittlinie; Titel, Joker,
Feldrahmen und „Karte n von m · Startwert“ kommen als seitengroßes SVG (`spielerkarten_svg`).

Oberfläche: `SpielDialog.svelte` (Zustand in `lib/spiel.svelte.ts`). Die Anzahl-Rückfragen (weniger/mehr
Zeichen als angegeben) sind reine Bedienlogik; Karten, Seiten und Raster kommen aus `tz-core`.

## Sortierkoffer (Übersichtsblätter, `uebersicht.rs`)

- **Modell:** `Uebersicht` enthält Projekte (je eigene `DruckConfig`, daraus folgt S1 oder S2), Koffer mit
  Zellen (nur belegte oder verbundene) und die `Beschriftung`. Vorgaben des Dokuments stehen nur in
  `Uebersicht::default()` und Geschwistern; die Oberfläche bekommt sie samt Grenzen über `app_info.uebersicht`.
- **Seiten:** `Aufbau::neu` baut Blätter und Beschriftungen aus Seitenelementen, daraus entstehen PDF
  (vektoriell) und die genaue PNG-Vorschau. `exportiere` schreibt je Export einen eigenen Ordner.
- **Grafiken** sind nicht eingebettet. `Vorlagensuche` probiert gespeicherten Pfad, dann Kategorie und Name.
  Auf den Servern liefert sie nur Dateien innerhalb der Vorlagenordner (`nur_in_ordnern`).
- **Datei:** `*.tzdg-uebersicht.json`: `{ format, version, uebersicht }` mit den vollständigen Projekten.
- **Oberfläche:** `lib/uebersicht.ts` (reine Rechenregeln: Einsetzen, Tauschen, Füllen),
  `lib/uebersicht.svelte.ts` (Zustand: unveränderlicher Stand, `aendern` legt den alten in den Verlauf),
  `lib/uebersichtZiehen.svelte.ts` (Ziehen), Komponenten `Uebersicht*.svelte`. Das Blatt auf dem Bildschirm
  zeichnet HTML mit denselben Maßen (`geometrie`); ändern sich Maße im Kern, muss es dort mitziehen.
- **Projekte der Web-App** liegen als normale Projektdateien in `DATA_DIR/projekte` (`tz-server/projekte.rs`),
  bewusst ohne Datenbank. Jeder Export und „Projekt speichern…“ schreibt dorthin.
- **Übersichten der Web-App** liegen ebenso in `DATA_DIR/uebersichten` (`tz-server/uebersichten.rs`), aber nur durch
  „Übersicht speichern…“ oder Hochladen. Das Lesen und Schreiben beider Ordner steht in `tz-server/ablage.rs`.
  Der ungespeicherte Stand liegt mit Name im `localStorage`.

## Konventionen

- Rust: `cargo fmt` (rustfmt.toml), `cargo clippy -D warnings`, deutsche Fachbegriffe in Namen
  wie in der Python-Version (`zeichen`, `vorlage`, `beschnitt` …), Doku-Kommentare auf Deutsch
- Werkseinstellungen stehen **nur** in `DruckConfig::default()`. Neue Einstellung: Feld +
  Default + Prüfung in `pruefe()` + Eingabefeld im Einstellungsdialog
- Die Oberfläche hält keine Modus-Labels vor, sie kommen aus `Modus::info()` über `app_info`
- Systemkonstanten (Einheiten, Trim-Schwellen, Faktoren) liegen als `const` im jeweiligen Modul
- Tests: Unit-Tests je Modul, Ende-zu-Ende-Tests in `crates/tz-core/tests/export.rs`

## Bedienkonzept der Oberfläche

`uebersicht.offen` zeigt den Bereich „Sortierkoffer beschriften“ (`UebersichtSeite.svelte`), sonst
schaltet `store.startseite` zwischen `Startseite.svelte` (Karten „Was möchtest du machen?“) und der
Arbeitsansicht um. Der Zustand (Projekt, Vorschau) bleibt beim Wechsel erhalten. Eine neue Funktion
bekommt dort eine Karte in `zeichenKarten` bzw. `spielKarten`. Spiele öffnen sich als Dialog über der
Startseite. Der Spiele-Server hat eine eigene (`spiele/SpieleStartseite.svelte`); die Gestaltung liegt für
beide in `StartRahmen.svelte`.

**Touren:** Jeder Bereich hat eine eigene Tour (`TOUREN` in `lib/tour.ts`, für den Spiele-Server
`SPIELE_SERVER_TOUREN`). `App.svelte` bzw. `SpieleApp.svelte` leitet den aktuellen Bereich ab und startet dessen Tour beim ersten Betreten. `lib/touren.svelte.ts` merkt
sich gesehene Touren: PC-App in `settings.json` (`touren_gesehen`), Web-Version je Browser im `localStorage`.
Ein neuer Bereich braucht einen Eintrag in `TourBereich` und `TOUREN` und seinen Fall in `bereich`
(`App.svelte` bzw. `SpieleApp.svelte`).

**Begriff:** In der Oberfläche heißt die Zeichenliste samt Einstellungen **„Projekt“**. Im Code und im
Dateiformat (`tzdg-session`) heißt sie weiter Auftrag bzw. Session, damit alte Dateien lesbar bleiben.

Zustand in `app/src/lib/store.svelte.ts`. Die Vorschau zeigt genau eine `Ansicht`:

- `vorlage`: Katalog-Vorlage mit Entwurfs-Parametern (Standard-Modus, Anzahl 1). „Hinzufügen“ legt
  einen Posten an; die Ansicht bleibt, damit dieselbe Vorlage erneut mit anderem Text folgen kann. Am
  Telefon wechselt der Reiter danach zurück zu den Vorlagen.
- `posten`: ein Auftragseintrag. Bearbeitet wird ein Entwurf; erst „Änderung speichern“ schreibt ihn
  zurück. „Als neu hinzufügen“ legt eine Kopie mit dem Entwurf an.
- `mehrfach`: ab zwei angehakten Posten („Checkbox gewinnt“). Je Feld `gemischt` (unterschiedliche
  Werte, grau) und `geaendert`; gespeichert werden nur geänderte Felder.
  Die abweichende Grafikgröße (`grafik_max_mm`) zählt als ein Feld: Breite und Höhe gelten zusammen.

Im Katalog angehakte Vorlagen (`vorlagenMarkiert`) sind davon unabhängig: Sie ändern die Ansicht nicht
und kommen gemeinsam mit Standard-Parametern ins Projekt.

Jeder Wechsel läuft über `darfWechseln()` (Rückfrage Speichern/Verwerfen/Zurück). Der Auftrag wird über
`gruppiere()` als Kategorienbaum angezeigt; `postenSortiert` (Anzeige-Reihenfolge) ist auch die
Export-Reihenfolge und die Nummerierung in `Hinweise.txt`.

## Einstellungen und Sessions

- `settings.json` neben der EXE (Fallback: App-Konfigurationsordner, siehe `app/src-tauri/src/protokoll.rs`): `{ config, vorlagen_ordner, ausgabe_ordner,
  export_format, standard_modus }`. Fehlende Felder werden mit Werkseinstellungen gefüllt
  (`#[serde(default)]`). Alte Dateien bleiben dadurch lesbar
- Session-Datei (`*.tzdg.json`): `{ format: "tzdg-session", version: 1, config, posten[] }`.
  Nach jedem Export legt der Export-Dialog sie automatisch als `<Ordnername>.tzdg.json` im
  Ausgabeordner ab (UI-Seite, weil Name und Kategorie der Posten nur dort bekannt sind)
- Die Modus-Namen sind identisch zur Python-Version (`ov_staerke`, `ohne_text`, …)

## Server im Container (Druckgenerator und Spiele-Server)

Zwei getrennte Images aus einem Dockerfile (Ziele `web` und `spiele`):

- **`tz-web`** – Druckgenerator im Browser: dieselben Befehle wie die Desktop-App unter
  `POST /api/befehl/<name>`, Startseite `index.html`; Online-Bingo per `ONLINE_BINGO`
  (Standard an, gemeldet an die Oberfläche über `app_info.online_bingo`).
- **`tz-spiele`** – eigenständiger Spiele-Server mit eigenem Vorlagenordner, eigenen
  Schriften und eigenem Zugangscode: nur die Befehle des Spiele-Dialogs (Allowlist in
  `main.rs`), Zeichen-Sets und Online-Bingo, Startseite `spiele.html`.
- **`tz-server`** – gemeinsame Bausteine: Konfiguration, Anmeldung, SQLite (jeder Server
  bringt seine Migrationen mit; Schritt 1 ist immer die Sitzungstabelle), Befehle,
  Downloads, Sicherheits-Header, Router-Rahmen (`server::router`), Start mit Aufräumen,
  `health`, `selbsttest` und Datensicherung (`sicherung.rs`: Online-Backup nach
  `DATA_DIR/sicherung/` nur bei Änderungen, Wiederherstellung beim Start aus
  `DATA_DIR/wiederherstellen/`, Befehl `sicherung`). Server mit eigenem Zustand (Spiele) halten die gemeinsame
  `Basis` (Online-Bingo liegt ebenfalls hier: `bingo.rs`, `db_bingo.rs`).

Die Oberfläche ist eine Codebasis mit zwei Einstiegen (`index.html`, `spiele.html`, Vite
Multi-Page). Unterschiede kapseln `lib/api.ts` (Transport, `istWeb`, `istSpieleServer`) und
`lib/plattform.ts` (Dateien: Dialoge in der App, Download/Upload im Browser). Der
Spiele-Server zeigt den Spiele-Dialog als ganze Seite (`SpielDialog` mit `alsSeite`).

| Was | Wo im Container | Variable |
|---|---|---|
| Datenbank (Sitzungen; Spiele: Sets, Online-Bingo) | `/app/data/tzdg-web.db` bzw. `tzdg-spiele.db` | `DATA_DIR` |
| Einstellungen | `/app/data/settings.json` | `DATA_DIR` |
| Exporte (24 h, dann gelöscht) | `/app/data/exporte/<zufällig>/` | `DATA_DIR` |
| Vorlagen (nur lesend) | `/app/vorlagen` | `VORLAGEN_DIR` |
| Schriften der Vorlagen | `/app/schriften` | `SCHRIFTEN_DIR` |

**Technikentscheidungen** (Abweichungen vom Webapp-Baukasten, der Node/Python und Vue vorsieht)
- **Rust statt Node/Python:** Der Rendering-Kern ist Rust; ein eigener Server-Stack hätte ihn
  nachbauen oder über eine Brücke ansprechen müssen. So bleiben Desktop und Web eine Codebasis.
- **Svelte 5 statt Vue + Design-Paket:** Die bestehende Oberfläche wird unverändert
  weiterverwendet; ein Neubau hätte zwei Oberflächen erzeugt.
- **Keine Benutzerkonten:** Ein gemeinsamer Zugangscode (`ZUGANG_CODE`) schützt die
  Instanz. Nach der Anmeldung gilt ein Sitzungs-Cookie (`HttpOnly`, `SameSite=Lax`,
  `Secure`); in SQLite steht nur der SHA-256-Hash des Tokens. Nach 10 Fehlversuchen in
  15 Minuten wird die Adresse gesperrt, jeder Fehlversuch wartet 0,5 s.
- **Einstellungen sind gemeinsam** für alle Nutzer der Instanz (eine Datei im Datenordner).
- **Pfadprüfung:** Jeder Pfad aus dem Browser muss im Vorlagenordner (bzw. beim Download im
  Exportordner) liegen (`canonicalize` + Präfix). Ordner wählen und Dateien öffnen gibt es
  im Browser nicht.
- **CSP** ohne Fremdquellen; `style-src 'unsafe-inline'` ist nötig, weil Svelte Stile
  als `style`-Attribute setzt (Rasterbreiten, Zoom), `img-src data:` für Vorschaubilder.
- **Telefon:** Unter 760 px Breite zeigt die Oberfläche die Bereiche als Reiter
  (Ordner, Vorlagen, Projekt, Vorschau; im Spiele-Dialog Vorlagen, Auswahl, Vorschau);
  Dialoge füllen den Bildschirm.
- **Schriften:** gemeldet wird, sobald die zuerst genannte Schrift einer Vorlage fehlt,
  auch wenn eine in der Vorlage genannte Ersatzschrift greift („X (ersetzt durch Y)“).
  Beim Start schreibt der Server die Anzahl geladener Schriftfamilien ins Log.
- **Zeichen-Sets:** Pfade relativ zum Vorlagenordner; beim Laden wird jeder Pfad wieder auf den
  Vorlagenordner geprüft, fehlende werden gemeldet und übersprungen. Regeln in `tz-befehle` (`sets.rs`),
  Ablage der Server in der Datenbank (`tz-server` `sets.rs`, `/api/spiele/sets`), der PC-App in `sets.json`
  (Tauri-Befehle `sets_liste`, `set_*`; die Umschaltung steht in `api.ts`).
- **Austausch zwischen den Apps:** Set-Datei `{ format: "tzdg-set", version: 1, name, zeichen: [{ pfad, name?,
  bild? }] }`, gelesen und geschrieben in `app/src/lib/setdatei.ts` (dort auch Projekt → Set). `bild` ist das
  Memory-Bild als JPEG (Base64). Fremde Pfade löst der Befehl `vorlagen_finden` auf
  (`Vorlagensuche::finde_alle`): gespeicherter Pfad, Kategorie und Name, zuletzt der eindeutige Name.
- **Datenbank des Druckgenerators:** Schema 2 enthielt früher Online-Bingo, Schritt 3 löschte
  die Tabellen bei der Trennung; seit Online-Bingo als Schalter zurück ist, legen Schritt 4 und 5
  sie in der aktuellen Form wieder an.
- **Leere Zahlenfelder:** Ein geleertes Eingabefeld liefert `null`; `api.ts` füllt solche
  Lücken vor jeder Anfrage mit den Werkseinstellungen (`fuelleLuecken`), auch beim Laden.

**Betrieb:** Multi-Stage-Dockerfile (Node → Rust → gemeinsame Laufzeit `debian:trixie-slim`
→ je Server ein Ziel); die Laufzeit ist ausgedünnt (nur glibc, libgcc, dash, tini, Schriften,
Zeitzonen; keine Paketverwaltung, kein `ls`/`cat`), Nutzer 1000:1000, tini als PID 1, Build-Probe `selbsttest`,
Healthcheck `health` (alle 2 Minuten), erste Logzeile mit Version und Build-Datum. Images auf
GHCR, Trivy-Scan, wöchentlicher Neubau von letztem Release und `development`, Dependabot für cargo, npm,
Docker und Actions. Compose-Vorlagen unter `deploy/`.

### Online-Bingo (`crates/tz-server/src/bingo.rs`, `db_bingo.rs`, `app/src/bingo/`)

Eine **Spielsitzung** hat einen Leitungs-Link und einen gemeinsamen Teilnahme-Link; darin
werden nacheinander **Runden** gespielt.

- **Links:** Teilnahme-Link und QR-Code nutzen `APP_URL` (öffentliche Adresse hinter dem
  Reverse-Proxy), sonst die aufgerufene Adresse; bei einer Adresse aus dem lokalen Netz warnt
  die Leitungsseite. Kopieren funktioniert auch über `http://` (Ersatzweg ohne Clipboard-API).
- **Tokens:** 256 Bit Zufall, gesucht wird per SHA-256-Hash. Das Leitungs-Token steht
  zusätzlich in `leitung_token` (Schema `LEITUNG_SCHEMA`), damit die Übersicht mit Zugangscode
  jede Sitzung öffnen kann; ältere Sitzungen bekommen es nachgetragen, sobald die Leitung sie
  mit ihrem Link öffnet. Wer den Zugangscode hat, darf ohnehin jede Sitzung löschen. Im Browser stehen sie nur
  im URL-Fragment (`/bingo#l=…`, `/bingo#t=…`) und gehen als Header (`x-bingo-leitung`,
  `x-bingo-teilnahme`) an den Server – so landen sie weder in Logs noch in Referrern, und die
  eigenen Header schützen zugleich vor CSRF. Das Teilnahme-Token wird aus dem Leitungs-Token
  abgeleitet (Hash), damit die Leitung den Link jederzeit wieder anzeigen kann.
- **Teilnehmer** erhalten beim Beitreten ein Geräte-Cookie (`tzdg_bingo`, `HttpOnly`,
  `Path=/api/bingo`). Gibt ein anderes Gerät denselben Namen ein, entsteht eine
  Übernahme-Anfrage; erst nach Zustimmung der Leitung gilt das neue Gerät, das alte verliert
  den Zugang. Falsche Teilnahme-Tokens zählen als Fehlversuche (Sperre wie beim Zugangscode).
- **Runden:** Beim Start werden alle Teilnehmer aufgenommen und die Karten mit
  `tz_core::bingo::lose_karten` ausgelost (Startwert aus der Zufallsquelle). Die
  Zugreihenfolge wird beim Start gemischt und gespeichert; „Ziehen“ zählt nur weiter. Je
  Sitzung bleibt nur die aktuelle Runde gespeichert.
- **Markieren und Gewinnen:** Höchstens so viele Markierungen wie Ziehungen (verrät nicht,
  *was* gezogen wurde – anders als ein Ablehnen nicht gezogener Felder). Ein Bingo ist gültig,
  wenn eine Reihe, Spalte oder Diagonale vollständig markiert ist und alle markierten Zeichen
  darin gezogen sind (`gueltiges_bingo`, geprüft je Feld mit `BingoKarte::gewonnen`). Die
  Leitung sieht je Teilnehmer Treffer (ohne Joker), richtig und falsch markierte Felder sowie
  „Bingo markiert“ (ein Ruf wäre gültig) bzw. „Reihe gezogen, nicht markiert“.
- **Meldungen:** Jede neue Meldung öffnet bei der Leitung ein Fenster (über der
  Beamer-Ansicht) mit der Karte des Teilnehmers und hervorgehobener Gewinnreihe (bzw. der
  gezogenen, aber nicht markierten Reihe), dazu Signalton (Web Audio, nach dem ersten
  Klick freigeschaltet) und blinkender Seitentitel.
- **Gleiche Namen:** Beim Anlegen bekommen gleichnamige Zeichen den Ordnernamen angehängt,
  notfalls eine Nummer; der Spiele-Dialog markiert doppelte Namen schon vorher.
- **Zeichen:** Beim Anlegen einmal als PNG (256 px, Data-URL) in `bingo_zeichen` gespeichert.
  Teilnehmer bekommen die Bilder **ohne Namen** (die Namen zu erkennen ist das Spiel); im
  Modus „verteilt“ nur die Namen der bereits gezogenen Zeichen. Je Runde wählt die Leitung
  eine Teilmenge dieser Zeichen.
- **Live:** Long-Polling statt SSE (`GET …?stand=n` antwortet sofort bei einer Änderung, sonst
  nach 25 s). Grund: Header-Tokens lassen sich mit `EventSource` nicht senden, und Long-Polling
  läuft ohne Sonderkonfiguration durch Reverse-Proxys.
- **Löschen:** „Spielsitzung beenden“ löscht per `ON DELETE CASCADE` alles; der stündliche
  Aufräumlauf löscht Sitzungen ohne Aktivität seit 7 Tagen (Aktivität = Änderung, nicht
  bloßes Zuschauen). Alle Wege (Leitung, Übersicht, Aufräumen) laufen über
  `sitzung_loeschen`/`Staende::entfernen`, damit auch der Live-Zähler im Speicher verschwindet.
- **Übersicht:** `GET /api/bingo/sitzungen`, `GET /api/bingo/sitzungen/{id}/leitung` und
  `DELETE /api/bingo/sitzungen/{id}` nur mit Zugangscode. Die Liste liefert Bezeichnung, Zähler,
  Zeiten und `oeffnen` (Token bekannt), nie Tokens; das Token gibt es erst beim Klick auf
  „Öffnen“ einzeln. Die Bezeichnung (Schema `BEZEICHNUNG_SCHEMA`) setzt die Leitung per Aktion
  `bezeichnung`. Der Browser merkt sich geöffnete Leitungs-Tokens zusätzlich in `localStorage`
  (`tzdg-bingo-leitung`, je Sitzungs-Kennung).

### Online-Memory (`crates/tz-server/src/partie.rs`, `memory.rs`, `db_memory.rs`, `paarbilder.rs`, `app/src/memory/`)

- **Regeln** ohne Datenbank und Netz in `partie.rs`. Sitzungen, Teilnehmer, Links und Übersicht sind die
  des Online-Bingos (`spielart = 'memory'`).
- **Verdeckte Karten:** Der Server liefert zu ihnen nur „verdeckt“, nie den Inhalt, auch nicht an die Leitung.
- **Hinterlegte Bilder** (`paarbilder.rs`): Schlüssel ist der Pfad der Vorlage relativ zum Vorlagenordner,
  gespeichert in der Datenbank (damit in der Sicherung). Neu als JPEG kodiert (ohne Metadaten) in zwei
  Größen: 1200 px (rund 100 mm bei 300 DPI, Reserve für den Druck) und 512 px für das Spiel.
  Verwalten nur mit Zugangscode; Mitspieler erhalten nur die Bilder ihrer Runde.
- **Runde:** kopiert ihre Bilder beim Start. Spätere Änderungen wirken erst ab der nächsten Runde.
