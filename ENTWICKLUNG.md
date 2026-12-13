# Entwicklung – Taktische Zeichen Druckgenerator

Technische Informationen für Mitwirkende. Die Beschreibung für Anwender steht in der [README](README.md).

Version 0.9 / 2.0 ist eine Neuentwicklung in **Rust + Tauri**. Die frühere Python-Version (bis v0.8.x)
liegt weiterhin in der Git-Historie (letzter Stand: Commit `5499f7a`).

## Kernidee: alles bleibt Vektor

Die Vorlage (SVG, Pseudo-SVG oder PNG/JPG) und die Beschriftung werden als getrennte Ebenen direkt
ins PDF geschrieben. Rasterbilder entstehen nur beim PNG-Export und für die Vorschau. Daraus folgt:

- Text, Linien und SVG-Grafiken sind im PDF gestochen scharf. Wahlweise wird der Text in Pfade
  umgewandelt (Standard) oder die Schrift eingebettet.
- Kopien kosten fast nichts: Jede Grafik und jedes Overlay wird einmal eingebettet und beliebig oft
  platziert.
- Ein Export mit 8 Zeichen dauert ca. 0,2 s. ImageMagick, Multiprocessing und Template-Caching der
  Python-Version sind nicht mehr nötig.
- PDF-Einzelzeichen haben eine TrimBox (Endformat) und eine BleedBox (mit Beschnitt), so wie
  Druckereien es erwarten.

## Aufbau

```
.
├── crates/
│   ├── tz-core/      Rendering-Kern (reines Rust, ohne GUI, vollständig getestet)
│   └── tz-cli/       Kommandozeile `tzdg` (Tests, Automatisierung, Batch)
├── app/
│   ├── src/          Oberfläche (Svelte 5 + TypeScript)
│   ├── src-tauri/    Desktop-Hülle (Tauri 2), dünne Schicht über tz-core
│   └── scripts/      Build-Hilfen (z.B. Lizenztexte erzeugen)
└── docs/             Architektur, Roadmap, Bilder für die README
```

Details: [docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md) · offene Punkte: [docs/ROADMAP.md](docs/ROADMAP.md) ·
Hinweise für KI-Assistenten: [CLAUDE.md](CLAUDE.md)

## Entwickeln

Voraussetzungen: Rust (stable), Node.js in der Version aus [`app/.node-version`](app/.node-version)
(einzige Quelle: CI und Release lesen die Datei, `engines` in `app/package.json` passt dazu). Unter Linux zusätzlich die WebKitGTK-Pakete
(`libwebkit2gtk-4.1-dev`, `librsvg2-dev`).

```bash
cargo test                      # Kern + CLI testen (ohne GUI-Abhängigkeiten)

cd app
npm install
npx tauri dev                   # App mit Hot-Reload starten
npx tauri build                 # Release-Build (Windows: NSIS-Installer)
```

Vor jedem Commit müssen grün sein: `cargo fmt --all --check`,
`cargo clippy -p tz-core -p tz-cli --all-targets -- -D warnings`, `cargo test` und in `app/`
`npm run check`.

## Kommandozeile `tzdg`

```bash
cargo run -p tz-cli -- config                    # Werkseinstellungen als JSON
cargo run -p tz-cli -- scan <vorlagenordner>     # Katalog als JSON
cargo run -p tz-cli -- pruefen <vorlagenordner>  # alle Vorlagen laden: Lesefehler, fehlende Schriften
cargo run -p tz-cli -- export auftrag.json       # Export laut Auftrag
cargo run -p tz-cli -- vorschau zeichen.json vorschau.png 800
cargo run -p tz-cli -- spiel spiel.json          # Memory/Quiz/Bingo als PDF
cargo run -p tz-cli -- spiel-vorschau spiel.json 1 seite.png 100   # Seite 1 des Spiels als PNG
```

Jeder Spiel-Export schreibt eine Sitzungsdatei `<Zeit>_<Kurz>_<n>_Zeichen.tzdg-spiel.json` (gleiches Format, direkt wieder mit `tzdg spiel` nutzbar).

Beispiel `spiel.json` (`art`: `memory` oder `quiz`; `name` korrigiert den Namen auf der Karte, sonst Dateiname):

```json
{
  "art": "memory",
  "ziel_ordner": "C:/Ausgabe",
  "zeichen": [
    { "vorlage": { "art": "datei", "pfad": "C:/Vorlagen/THW_Fahrzeuge/MzKW.svg" } },
    { "vorlage": { "art": "datei", "pfad": "C:/Vorlagen/Einheiten/Zugtrupp.svg" }, "name": "Zugtrupp" }
  ]
}
```

Beispiel `auftrag.json`:

```json
{
  "format": "pdf_bogen",
  "ziel_ordner": "C:/Ausgabe",
  "config": { "layout": "s2", "s2": { "hoehe_mm": 47.5, "breite_mm": 45 } },
  "posten": [
    { "vorlage": { "art": "datei", "pfad": "C:/Vorlagen/THW_Fahrzeuge/MzKW.svg" },
      "modus": "ov_staerke", "text": "Musterstadt", "kopien": 4 },
    { "vorlage": { "art": "blanko", "blanko": "leer" }, "modus": "freitext" }
  ]
}
```

## Branches

| Branch | Zweck |
|---|---|
| `main` | Veröffentlichter Stand. Nur per Pull Request aus `development`, Releases nur von hier |
| `development` | Integrationszweig: alle Änderungen landen zuerst hier und werden gemeinsam getestet |
| `feature/*`, `fix/*`, `claude/*` | Arbeitszweige, per Pull Request nach `development` |
| `legacy-python-app` | Alter Stand der Python-Version (nur lesen) |

Ablauf:

1. Arbeitszweig von `development` abzweigen, Pull Request nach `development` mit **„Squash and merge“**
   (ein Commit pro Thema; der Titel des Pull Requests wird zur Commit-Nachricht).
2. Für ein Release Pull Request `development` → `main` mit **normalem Merge-Commit**
   (nicht „Squash“, sonst laufen die Branches auseinander).
3. Release per „Run workflow“ auf `main` starten (siehe unten).
4. Danach `main` zurück nach `development` mergen: Der Workflow committet die neue Version auf
   `main`, und auch sonst darf nichts nur auf `main` liegen.

Nie direkt auf `main` arbeiten, auch nicht über die GitHub-Weboberfläche (z.B. README).

## Build und Release per GitHub Actions

Der Workflow `.github/workflows/build.yml` prüft bei jedem Push und Pull Request (Tests, Clippy,
Oberfläche; bei PRs aus diesem Repository nicht doppelt). Der Windows-Build (portable EXE, optional
Installer) läuft nur manuell über **Actions → „Test, Build und Release“ → „Run workflow“**.

**Nur bauen:** Feld „version“ leer lassen. Die portable ZIP liegt danach als Artefakt am Workflow-Lauf.
Dieser Testbau nutzt ein schnelleres Profil (dünne LTO, 16 Codegen-Units, per `CARGO_PROFILE_RELEASE_*`
im Workflow); Releases bauen mit der vollen Optimierung aus `Cargo.toml`.

**Installer:** Der Windows-Installer (NSIS) entsteht nur, wenn beim Start der Haken „installer“ gesetzt
ist. Er wird nur auf Rechnern gebraucht, auf denen Microsoft WebView2 fehlt; sonst genügt die portable
ZIP. Ohne den Haken läuft `tauri build --no-bundle` (nur EXE).

**Release:** Branch `main` wählen, im Feld „version“ die Version ohne `v` eintragen,
z.B. `2.0.0-pre-release` oder `2.0.0`, und starten. Der Workflow

1. prüft die Version (gültige SemVer: `X.Y.Z` oder `X.Y.Z-zusatz`) und dass der Tag `vX.Y.Z` noch
   nicht existiert,
2. übernimmt sie mit `node app/scripts/version-setzen.mjs <version>` in `Cargo.toml`,
   `app/package.json`, `app/package-lock.json`, `app/src-tauri/tauri.conf.json` und die Kopfzeile
   von `CLAUDE.md` (inkl. „Updated“-Datum) sowie das Versions-Abzeichen im Kopf der `README.md`
   (Vorabversion orange, sonst grün; die Nummer erscheint u.a. im Hinweis auf den Druckbögen),
3. baut, legt das Release als Entwurf mit der ZIP (und mit Haken „installer“ dem Installer) an und
   veröffentlicht es erst danach.
   Dabei entsteht der Tag auf dem gebauten Commit,
4. committet die neue Version (inkl. `Cargo.lock`) als `Chore: Version … nach Release uebernehmen`
   auf den gewählten Branch, damit lokale Builds und Vorschauen dieselbe Nummer zeigen. Das entfällt
   bei einem Entwurf (er könnte verworfen werden) und schlägt nur dieser Schritt fehl (z.B. bei
   geschütztem Branch), bleibt das Release gültig; die Version ist dann von Hand anzuheben
   (`node app/scripts/version-setzen.mjs <version>`).

Versionen mit Bindestrich (`2.0.0-pre-release`, `2.0.0-rc.1`) werden als **Vorabversion**
veröffentlicht, Versionen ohne (`2.0.0`) als „Latest“-Release. Die Beschreibung wird aus den
Commits erzeugt und kann auf der Website jederzeit bearbeitet werden. Wer sie vor dem
Veröffentlichen schreiben möchte, setzt beim Start den Haken „entwurf“ und veröffentlicht den
Entwurf anschließend selbst unter „Releases“.

> **Wichtig:** Kein Release vorab auf der Website anlegen. GitHub-Releases sind nach dem
> Veröffentlichen unveränderlich; danach lassen sich keine Dateien mehr anhängen.

## Lizenzen der Komponenten

`app/scripts/lizenzen.mjs` erzeugt vor jedem `tauri build` die Datei `LIZENZEN-DRITTANBIETER.txt` mit
den Lizenztexten aller in der Windows-Anwendung enthaltenen Komponenten (Rust-Abhängigkeiten laut
`cargo metadata` + Laufzeit-Pakete der Oberfläche). Sie wird Installer und portabler ZIP beigelegt.
Übersicht: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Dateien neben der EXE (portable Nutzung)

| Pfad | Inhalt |
|------|--------|
| `Taktische_Zeichen_Grafikvorlagen/` | Standard-Vorlagenordner (in der App änderbar) |
| `Taktische_Zeichen_Ausgabe/` | Standard-Ausgabeordner (änderbar) |
| `fonts/` | zusätzliche Schriften (TTF/OTF), die nicht installiert sein müssen |
| `settings.json` | Einstellungen |
| `Logs/JJJJ-MM-TT.log` | Protokolle (die letzten 30 Tage) |
| `LIZENZEN-DRITTANBIETER.txt` | Lizenztexte aller Fremdkomponenten |

Ist der Ordner der EXE schreibgeschützt (z.B. nach Installation unter `C:\Programme`), legt die App
`settings.json` und `Logs/` unter `%APPDATA%\de.thw.taktische-zeichen-druckgenerator\` ab.
