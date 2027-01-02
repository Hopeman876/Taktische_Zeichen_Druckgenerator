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
│   ├── tz-cli/       Kommandozeile `tzdg` (Tests, Automatisierung, Batch)
│   ├── tz-befehle/   Befehle, die Desktop-App und Server gemeinsam nutzen
│   ├── tz-server/    gemeinsame Server-Bausteine (Anmeldung, SQLite, Befehle, Downloads, Healthcheck)
│   ├── tz-web/       Druckgenerator im Browser (Docker)
│   └── tz-spiele/    Spiele-Server: Spiele als PDF, Online-Bingo, Zeichen-Sets (Docker)
├── app/
│   ├── src/          Oberfläche (Svelte 5 + TypeScript): index.html (Druckgenerator, App und Web)
│   │                 und spiele.html (Spiele-Server, Einstieg src/spiele/)
│   ├── src-tauri/    Desktop-Hülle (Tauri 2), dünne Schicht über tz-core
│   └── scripts/      Build-Hilfen (z.B. Lizenztexte erzeugen)
├── Dockerfile        beide Images (Ziele `web` und `spiele`)
├── deploy/           Compose-Vorlagen und .env.example je Container
└── docs/             Architektur, Roadmap, Bilder für die README
```

Details: [docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md) · offene Punkte: [docs/ROADMAP.md](docs/ROADMAP.md) ·
Hinweise für KI-Assistenten: [CLAUDE.md](CLAUDE.md)

## Entwickeln

Voraussetzungen: Rust (stable), Node.js in der Version aus [`app/.node-version`](app/.node-version)
(einzige Quelle: CI und Release lesen die Datei, `engines` in `app/package.json` passt dazu). Unter Linux zusätzlich die WebKitGTK-Pakete
(`libwebkit2gtk-4.1-dev`, `librsvg2-dev`).

```bash
cargo test -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele   # ohne GUI-Abhängigkeiten

cd app
npm install
npx tauri dev                   # App mit Hot-Reload starten
npx tauri build                 # Release-Build (Windows: NSIS-Installer)
```

Vor jedem Commit müssen grün sein: `cargo fmt --all --check`,
`cargo clippy -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele --all-targets -- -D warnings`,
`cargo test -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele` und in `app/` `npm run check`.

## Server im Container (Druckgenerator und Spiele-Server)

Dieselbe Oberfläche läuft auch im Browser. `app/src/lib/api.ts` erkennt, ob sie in der
Desktop-App läuft (`invoke` über Tauri) oder im Browser (`POST /api/befehl/<name>`, gleiche
Namen und Argumente). Fortschritt kommt im Browser per Server-Sent Events
(`/api/fortschritt`), Exporte werden heruntergeladen (`/api/download`, Ordner als ZIP).

- **`tz-web`** (Druckgenerator) bietet alle Befehle an, Startseite `index.html`; Online-Bingo
  per Schalter `ONLINE_BINGO`, Online-Schiffe-versenken per `ONLINE_SCHIFFE`, Online-Memory per
  `ONLINE_MEMORY` (alle Standard an).
- **`tz-spiele`** (Spiele-Server) bietet nur die Befehle des Spiele-Dialogs an (Liste in
  `crates/tz-spiele/src/main.rs`), Startseite `spiele.html`, dazu Zeichen-Sets
  (`/api/spiele/sets`), Online-Bingo (`/bingo`, `/api/bingo/…`), Online-Schiffe-versenken
  (`/schiffe`, `/api/schiffe/…`, Code in `tz-server` `schiffe.rs`, `db_schiffe.rs`) und Online-Memory
  (`/memory`, `/api/memory/…`, Code in `partie.rs`, `memory.rs`, `db_memory.rs`, `paarbilder.rs`). Die Spiele teilen
  sich Sitzungen, Teilnehmer und die Übersicht (`/api/bingo/sitzungen`). Nur Anlegen, Übersicht
  und die Bilder des Memorys brauchen die Anmeldung.
- Beide nutzen `tz-server` (Konfiguration, Anmeldung, SQLite mit Migrationen je Server,
  Sicherheits-Header, Healthcheck, Selbsttest und Online-Bingo in `bingo.rs`).

Lokal ohne Docker starten (Oberfläche vorher mit `npm run build` bauen):

```bash
cd app && npm run build && cd ..
ZUGANG_CODE=testcode123 COOKIE_SECURE=false PORT=18946 STATIC_DIR=app/dist \
  VORLAGEN_DIR=/pfad/zu/vorlagen DATA_DIR=/tmp/tzdg-daten cargo run -p tz-web
ZUGANG_CODE=spielcode123 COOKIE_SECURE=false PORT=18947 STATIC_DIR=app/dist \
  VORLAGEN_DIR=/pfad/zu/spielvorlagen DATA_DIR=/tmp/tzdg-spiele cargo run -p tz-spiele
# Browser: http://localhost:18946 (Druckgenerator), http://localhost:18947 (Spiele)
```

| Variable | Standard | Bedeutung |
|---|---|---|
| `ZUGANG_CODE` / `ZUGANG_CODE_FILE` | – (Pflicht) | Zugangscode, mind. 8 Zeichen (oder Datei mit dem Code) |
| `PORT` | `8080` | Port im Container |
| `DATA_DIR` | `/app/data` | Datenbank (`tzdg-web.db` bzw. `tzdg-spiele.db`), Einstellungen, `exporte/` (nach 24 h gelöscht) |
| `VORLAGEN_DIR` | `/app/vorlagen` | Vorlagenordner (nur lesend) |
| `SCHRIFTEN_DIR` | `/app/schriften` | Schriften der Vorlagen (in Compose Pflicht) |
| `STATIC_DIR` | `/app/static` | gebaute Oberfläche |
| `APP_NAME` | Taktische Zeichen Druckgenerator bzw. Spiele | Titel im Browser |
| `APP_URL` | – (aufgerufene Adresse) | öffentliche Adresse für Bingo-Teilnahme-Links und QR-Codes |
| `ONLINE_BINGO` | `true` | Druckgenerator: Online-Bingo anbieten (Spiele-Server: immer an) |
| `ONLINE_SCHIFFE` | `true` | Druckgenerator: Online-Schiffe-versenken anbieten (Spiele-Server: immer an) |
| `ONLINE_MEMORY` | `true` | Druckgenerator: Online-Memory anbieten (Spiele-Server: immer an) |
| `SESSION_MAX_AGE_HOURS` | `48` | Gültigkeit der Anmeldung |
| `COOKIE_SECURE` | `true` | Cookie nur über HTTPS (`false` nur zum Testen) |
| `PROXY_VERTRAUEN` | `false` | Client-Adresse aus `X-Forwarded-For` (Sperre nach Fehlversuchen) |
| `SICHERUNG_STUNDEN` | `1` | Datenbank-Sicherung nach `DATA_DIR/sicherung/` alle n Stunden, nur bei Änderungen (`0` = aus) |
| `TZ` | `Europe/Berlin` (Image) | Zeitzone für Ordnernamen und Logs |

Unterbefehle beider Server: `health` (Healthcheck, Exit-Code 0/1), `sicherung`
(Sicherungskopie der Datenbank nach `DATA_DIR/sicherung/`, neben dem laufenden Server) und `selbsttest`
(SQLite, Schriften, PDF, Zeitzone; läuft als Build-Probe im Dockerfile).

**Images bauen:** `docker build --target web -t taktische-zeichen-druckgenerator-web:local .`
bzw. `--target spiele -t taktische-zeichen-spiele:local`. In Cloud-Umgebungen ohne Docker
prüft das der Workflow [`docker-publish.yml`](.github/workflows/docker-publish.yml): Er baut
beide Images bei jedem Push auf `development` und `claude/**` (Tag = Zweigname), zu jedem
veröffentlichten Release (`:<version>` und `:latest`, aufgerufen aus `build.yml`) und jede
Woche das letzte Release und `development` neu (Sicherheitsupdates der Basis; der Zeitplan gilt
in der Fassung auf `main`). Danach prüft Trivy beide
Images auf behebbare Schwachstellen ([docs/schwachstellen.md](docs/schwachstellen.md)).

**Betrieb:** [docs/handbuch/betrieb.md](docs/handbuch/betrieb.md).

## Kommandozeile `tzdg`

```bash
cargo run -p tz-cli -- config                    # Werkseinstellungen als JSON
cargo run -p tz-cli -- scan <vorlagenordner>     # Katalog als JSON
cargo run -p tz-cli -- pruefen <vorlagenordner>  # alle Vorlagen laden: Lesefehler, fehlende Schriften
cargo run -p tz-cli -- schriften <vorlagenordner> [--export <ziel>]  # Schriften-Check, benötigte Schriften kopieren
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
veröffentlicht, Versionen ohne (`2.0.0`) als „Latest“-Release.

**Angezeigte Version:** Releases zeigen die reine Nummer (`2.3.0`), alle anderen Builds die Version aus
`Cargo.toml` mit Commit-Kennung (`2.3.0+a1b2c3d`), einheitlich in PC-App, Druckgenerator und
Spiele-Server sowie auf Druckbögen und in PDF-Metadaten. Das ermittelt `crates/tz-core/build.rs`:
`APP_VERSION` (setzen nur die Release-Workflows) ergibt die reine Nummer, sonst kommt der Commit aus
`GIT_SHA` (Docker-Bau) oder aus Git. Ohne beides steht dort `+unbekannt`.

**Change Notes:** Vor dem Release die Datei `docs/releases/v<version>.md` anlegen (z.B.
`docs/releases/v2.3.0.md`) und mit dem Release-PR nach `main` bringen. Der Workflow nimmt sie als
Beschreibung; eine erste Zeile `# Titel` wird zum Titel des Releases. Dort nur `# Version X.Y.Z`
schreiben (der Titel steht auch auf der Startseite des Repositorys) und das Thema der Version als
Überschrift `## …` in den Text setzen. Gegliedert für Nutzer, nicht als Commit-Liste: kurze
Einleitung, dann **Neu**, **Verbessert**, **Behoben** und **Hinweise für den Betrieb** (Umgebungsvariablen, Datenbank, Compose, neue Ordner). Leere Abschnitte weglassen.
Fehlt die Datei, erzeugt GitHub die Beschreibung aus den Pull Requests. Sie lässt sich auf der
Website jederzeit bearbeiten; wer sie dort vor dem Veröffentlichen schreiben möchte, setzt beim
Start den Haken „entwurf“ und veröffentlicht den Entwurf anschließend selbst unter „Releases“.

> **Wichtig:** Kein Release vorab auf der Website anlegen. GitHub-Releases sind nach dem
> Veröffentlichen unveränderlich; danach lassen sich keine Dateien mehr anhängen.

## Lizenzen der Komponenten

`app/scripts/lizenzen.mjs` erzeugt vor jedem `tauri build` die Datei `LIZENZEN-DRITTANBIETER.txt` mit
den Lizenztexten aller in der Windows-Anwendung enthaltenen Komponenten (Rust-Abhängigkeiten laut
`cargo metadata` + Laufzeit-Pakete der Oberfläche, Rust-Standardbibliothek, WebView2-Loader). Sie wird
mit der `LICENSE` Installer und portabler ZIP beigelegt. Hat ein Paket keine eigene Lizenzdatei, muss der
Text unter `app/lizenztexte/` liegen und im Skript unter `ERSATZTEXTE` stehen; sonst bricht der Bau ab
(die CI prüft das bei jedem Push).
Für die Docker-Images erzeugt das Dockerfile dieselbe Liste je Server
(`--paket tz-web` bzw. `--paket tz-spiele`, `--plattform <Linux-Ziel> --ziel <Datei>`); sie liegt unter
`/LIZENZEN-DRITTANBIETER.txt` und ist im „Über“-Dialog verlinkt.
Übersicht: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Dateien neben der EXE (portable Nutzung)

| Pfad | Inhalt |
|------|--------|
| `Taktische_Zeichen_Grafikvorlagen/` | Standard-Vorlagenordner (in der App änderbar) |
| `Taktische_Zeichen_Ausgabe/` | Standard-Ausgabeordner (änderbar) |
| `fonts/` | zusätzliche Schriften (TTF/OTF), die nicht installiert sein müssen |
| `settings.json` | Einstellungen |
| `Logs/JJJJ-MM-TT.log` | Protokolle (die letzten 30 Tage) |
| `LICENSE.txt` | Lizenz des Programms (GPL v3) |
| `LIZENZEN-DRITTANBIETER.txt` | Lizenztexte aller Fremdkomponenten |

Ist der Ordner der EXE schreibgeschützt (z.B. nach Installation unter `C:\Programme`), legt die App
`settings.json` und `Logs/` unter `%APPDATA%\io.github.hopeman876.taktische-zeichen-druckgenerator\` ab. Daten
unter der Kennung bis v2.3.0 übernimmt sie beim ersten Start (`app/src-tauri/src/umzug.rs`).
