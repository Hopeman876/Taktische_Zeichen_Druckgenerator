# Plan: Web-Version (Docker) und Bingo

Stand: 2026-12-13 · Status: **Entwurf, noch nicht freigegeben**

Kennzeichnung: **[fest]** = von dir vorgegeben · **[Standard]** = aus dem Webapp-Baukasten
bzw. den Projektregeln · **[offen]** = noch zu klären (Fragen am Ende des Chats).

## Festlegungen (2026-12-13)

- Bingo gedruckt **und** online, Feldgröße einstellbar (Standard 5×5 + Joker), Spielerkarte =
  Grafik, Ziehkarte = Name.
- Online-Modus je Runde einstellbar: **vor Ort** oder **verteilt**.
- Keine Benutzerkonten: **gemeinsamer Zugangscode** für Druckgenerator und „Runde anlegen“,
  Bingo-Mitspieler nur über ihren **geheimen Link**.
- Erreichbarkeit: **Internet über Reverse-Proxy (HTTPS)**.
- Frontend: **Svelte 5 bleibt** (Abweichung vom Baukasten, Begründung in `PROJECT.md`).
- Online-Runden werden **beim Beenden gelöscht**, ohne Aktivität spätestens nach **7 Tagen**.
- Druck-Bingo: 5×5 eine Karte je A4, 3×3/4×4 zwei Karten je A4. Web-Exporte nur als Download.

## Ziele

1. **Bingo als drittes Spiel**, gedruckt (Desktop-App, CLI, Web) und online mit
   individuellem Link je Mitspieler. [fest]
2. **Web-Version im Docker-Container** mit der vollen Oberfläche, Betrieb mit Dockhand auf der
   Synology. Die Desktop-App bleibt bestehen. [fest]
3. **Keine Benutzerkonten.** [fest] Lösung siehe Abschnitt „Zugriff ohne Konten“.

---

## Phase 1 - Bingo-Kern und Druck-Bingo (unabhängig von Docker)

**Stand: umgesetzt** (Kern `bingo.rs`, Seiten in `spiel.rs`, Dialog, Einstellungen, CLI, Tests).

**tz-core (`spiel.rs`, ggf. eigenes Modul `bingo.rs`)**
- `Spielart::Bingo` mit Label, Kurzname, Beschreibung. Die Serde-Namen der bestehenden Arten
  bleiben unverändert. [Standard]
- **Kartenerzeugung:** Jede Spielerkarte ist eine zufällige Auswahl und Anordnung der
  gewählten Zeichen. Ein **Startwert (Seed)** macht das Ergebnis reproduzierbar, z.B. für
  Nachdrucke oder für eine Online-Runde aus einem gedruckten Satz. [Standard]
- **Feldgröße** einstellbar von 3×3 bis 5×5, Standard 5×5 mit **Joker in der Mitte**
  (abschaltbar, nur bei ungerader Größe). [fest]
- **Inhalt:** Auf den Spielerkarten steht die **Grafik**, auf den Ziehkarten der **Name**. [fest]
- **Prüfungen:** Es braucht mindestens N² Zeichen (mit Joker N² − 1). Gleiche Karten werden
  vermieden, wenn das nicht geht, erscheint ein Hinweis. Bei wenigen Zeichen über dem Minimum
  kommt ein Hinweis „Karten ähneln sich stark“.
- **Gewinnprüfung** (Reihe, Spalte, Diagonale) als Kernfunktion, die das Online-Bingo
  mitbenutzt.
- Neue Einstellungen in `SpielOptionen` (Feldgröße, Joker, Anzahl Spielerkarten), Standards
  nur in `DruckConfig::default()`, Grenzen in `pruefe()`. [Standard]

**Druckausgabe (PDF, eine Datei)**
- Spielerkarten: eine Karte je A4-Seite (bei 3×3 bzw. 4×4 ggf. zwei je Seite) mit
  Kartennummer und Seed als Fußzeile. [fest: 5×5 eine Karte je Seite, 3×3/4×4 zwei]
- Ziehkarten mit Namen zum Ausschneiden, Raster und Schnittlinien wie beim Memory.
- Kontrollliste für die Spielleitung: alle Zeichen mit Name und kleiner Grafik zum Abhaken.
- Sitzungsdatei `.tzdg-spiel.json` mit Seed, damit sich der Export wiederholen lässt.

**Oberfläche und CLI**
- `SpielDialog.svelte`: dritte Spielart, Felder für Größe, Joker, Anzahl Karten, Seed
  (mit Knopf „neu würfeln“), Seitenvorschau wie bei Memory und Quiz.
- `tzdg spiel` versteht `"art": "bingo"`.
- Tests: Seed ist reproduzierbar, Karten unterscheiden sich, Mindestanzahl, Joker,
  Gewinnprüfung, Seitenplan.

## Phase 2 - Web-Version im Container

**Architektur** (Abweichungen vom Baukasten-Stack begründet in `PROJECT.md`)
- Neues Crate **`crates/tz-web`** (Rust, axum): Es bietet dieselben Befehle wie
  `app/src-tauri` als `POST /api/<befehl>` an und liefert das gebaute Svelte-Frontend aus.
  Ein Container, kein separater Webserver. [Standard]
- Das **Frontend bleibt Svelte 5.** `api.ts` erkennt, ob es in Tauri läuft: Dort wird
  `invoke` genutzt, im Browser `fetch`. Den Umbau auf Vue und das Design-Paket mache ich
  nicht. [fest]
- **SQLite** (WAL, Fremdschlüssel) für die Online-Bingo-Runden. Einstellungen liegen als JSON
  im Datenordner. [Standard]

**Was sich im Browser ändert**
| Desktop | Web |
|---|---|
| Ordner-Dialog für die Vorlagen | Vorlagenordner per Bind-Mount, schreibgeschützt (`/vorlagen`) |
| Export in einen Ausgabeordner | nur Download als ZIP bzw. PDF [fest] |
| „Ordner öffnen“, „Datei öffnen“ | entfällt bzw. wird zum Download |
| Sessions speichern/laden über Dateidialog | Download bzw. Upload der `*.tzdg.json` |
| Fortschritt über Tauri-Events | Server-Sent Events |
| Windows-Systemschriften | Schriften im Image plus optionaler Mount `/schriften` für eigene Schriften |

**Betrieb** [Standard]
- Multi-Stage-Dockerfile (Frontend bauen → Rust bauen → schlankes Runtime-Image), UID/GID
  1000, tini als PID 1, erste Logzeile mit Version, Build-Probe (PDF-Export eines Testzeichens).
- `docker-compose.yml` mit `${VAR}` und Pflichtwerten `:?`, `.env.example`, Härtung
  (`read_only`, `cap_drop: ALL`, `no-new-privileges`, Limits, Log-Rotation).
- `/api/health` prüft die Datenbank, den Vorlagenordner und den Datenordner. Healthcheck als
  eigenes Skript bzw. Unterbefehl des Server-Binaries (`tz-web health`), Intervall 2 Minuten.
- Image auf GHCR, Trivy-Scan, Neubau alle zwei Wochen, Dependabot (cargo, npm, docker,
  actions). Der bestehende Windows-Release-Workflow bleibt unverändert.
- PC und Telefon: Der Druckgenerator ist für den PC gedacht und am Telefon nur eingeschränkt
  sinnvoll. Online-Bingo ist für Telefone gebaut. [offen: Umfang der Mobilbedienung]

## Phase 3 - Online-Bingo

**Ablauf**
1. **Runde anlegen:** Zeichen auswählen (Katalog oder gespeicherter Spiel-Auftrag),
   Feldgröße, Joker, Anzahl Mitspieler, optional Namen der Mitspieler, **Modus „vor Ort“ oder
   „verteilt“**. [fest: einstellbar]
2. Die Spielleitung erhält **einen Leitungs-Link** und **je Mitspieler einen eigenen Link**,
   jeweils auch als QR-Code. Die Übersicht lässt sich drucken bzw. als PDF herunterladen
   (Ausschneide-Zettel mit QR-Code je Mitspieler).
3. **Mitspieler** öffnen ihren Link und sehen ihre Karte (Grafiken). Ein Tippen markiert ein
   Feld. Die Markierung wird gespeichert, damit nach dem Neuladen nichts verloren ist.
4. **Spielleitung** zieht per Knopf. Der Server lost aus und speichert die Reihenfolge.
   - *vor Ort:* Der Name erscheint groß bei der Spielleitung, z.B. für einen Beamer. Auf den
     Handys steht nur die Karte.
   - *verteilt:* Der gezogene Name und die Liste der bisher gezogenen erscheinen zusätzlich
     auf allen Handys.
5. **„Bingo!“-Knopf:** Der Server prüft gegen die gezogenen Zeichen, nicht gegen die
   Markierungen. Die Spielleitung sieht Meldungen und Fortschritt je Mitspieler live (SSE).
   Ob nach dem ersten Bingo weitergespielt wird, entscheidet die Spielleitung.
6. **Ende:** Die Runde wird geschlossen, die Links zeigen danach nur noch das Ergebnis.
   Beim Beenden werden Runde, Karten, Ziehungen und Links gelöscht. [fest]
   Für nie beendete Runden: Löschen nach 7 Tagen ohne Aktivität. [fest]

**Datenmodell (SQLite)**
`runde` (id, seed, feldgroesse, joker, modus, zeichen-JSON, status, angelegt, ablauf,
leitung_token_hash) · `mitspieler` (id, runde_id, name, karte-JSON, token_hash, markierungen) ·
`ziehung` (runde_id, nr, zeichen_index, zeitpunkt) · `meldung` (runde_id, mitspieler_id,
zeitpunkt, gueltig).

**Grafiken für Online-Karten:** Sie werden beim Anlegen der Runde einmal als PNG bzw. SVG
gerendert und im Datenordner abgelegt. Die Mitspieler-Endpunkte geben nur die Grafiken
ihrer eigenen Runde heraus, nie den ganzen Vorlagenkatalog.

## Zugriff ohne Konten

Statt Benutzerkonten zwei Ebenen. Für die Teile der Baukasten-MUSS-Regel „Serverseitige
Sessions/Login“, die nicht passen, ist das eine bewusste Abweichung. Sie wird in
`PROJECT.md` festgehalten. [fest: Zugangscode]

1. **Druckgenerator und „Runde anlegen“** (gibt Zugriff auf alle Vorlagen und den Export).
   Vorschlag:
   - **Gemeinsamer Zugangscode** (`ZUGANG_CODE` bzw. `ZUGANG_CODE_FILE`). Wer ihn eingibt,
     bekommt eine serverseitige Sitzung (Token-Hash in SQLite, HttpOnly-Cookie,
     `SESSION_MAX_AGE_HOURS`). Es gibt keine Benutzernamen und keine Konten. Rate-Limit auf
     die Eingabe.
   - Da die App über das Internet erreichbar ist, ist `ZUGANG_CODE` in Compose ein
     **Pflichtwert** (`:?`). Ohne Code startet der Container nicht.
2. **Bingo-Runden über geheime Links** (Fähigkeits-Links):
   - Je Link ein zufälliges Token mit mindestens 128 Bit. Die Datenbank speichert nur den
     Hash, der Vergleich läuft in konstanter Zeit.
   - Der **Leitungs-Link** darf ziehen, Meldungen sehen und die Runde beenden. Er wird nur
     beim Anlegen einmal angezeigt (und ist in der Übersichts-PDF enthalten).
   - Ein **Mitspieler-Link** darf nur die eigene Karte sehen und markieren und „Bingo“ melden.
   - Jede Anfrage prüft, ob Token, Runde und Mitspieler zusammenpassen. So gibt es keinen
     Zugriff über fremde IDs.
   - Die Links werden mit der Runde ungültig. Für einen einzelnen Mitspieler kann die Leitung einen
     neuen Link ausstellen, falls einer verloren geht oder weitergegeben wurde.
   - `Referrer-Policy: no-referrer` und `Cache-Control: private, no-store` auf den
     Bingo-Seiten, damit die Tokens nicht über Referrer oder Caches nach außen gelangen.
   - Mitspieler-Seiten brauchen keinen Zugangscode und sind über den Reverse-Proxy
     von außen erreichbar. [fest]

## Phase 4 - Dokumentation

`README.md` (Web-Version, Bingo, Screenshots), `ENTWICKLUNG.md` (Container-Build, Compose,
Release des Images), `docs/ARCHITEKTUR.md` (tz-web, Bingo-Kern), `docs/ROADMAP.md`,
`PROJECT.md` mit Festlegungen und begründeten Abweichungen, `CHANGELOG.md`, `CLAUDE.md`.

## Reihenfolge und Abhängigkeiten

Phase 1 → Phase 2 → Phase 3 → Phase 4. Phase 1 kann ich ohne die Web-Version umsetzen und
in einem eigenen PR nach `development` bringen. Phase 3 braucht Phase 2.
