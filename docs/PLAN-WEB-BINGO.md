# Plan: Web-Version (Docker) und Bingo

Stand: 2026-12-13 · Status: **abgeschlossen**; Online-Bingo ist seit 2026-12-14 Teil des eigenständigen Spiele-Servers (`docs/PLAN-SPIELE-SERVER.md`)

Kennzeichnung: **[fest]** = von dir vorgegeben · **[Standard]** = aus dem Webapp-Baukasten
bzw. den Projektregeln · **[offen]** = noch zu klären (Fragen am Ende des Chats).

## Festlegungen (2026-12-13)

- Bingo gedruckt **und** online, Feldgröße einstellbar (Standard 5×5 + Joker), Spielerkarte =
  Grafik, Ziehkarte = Name.
- Online-Modus je Runde einstellbar: **vor Ort** oder **verteilt**.
- Keine Benutzerkonten: **gemeinsamer Zugangscode** für Druckgenerator und „Spielsitzung
  anlegen“. Bingo-Teilnehmer über **einen gemeinsamen Link** mit temporärem Namen; die Karten
  entstehen erst, wenn die Leitung bestätigt, dass alle da sind. **Mehrere Runden unter
  demselben Link.**
- Erreichbarkeit: **Internet über Reverse-Proxy (HTTPS)**.
- Frontend: **Svelte 5 bleibt** (Abweichung vom Baukasten, Begründung in `docs/ARCHITEKTUR.md`, Abschnitt Web-Version).
- Online-Spielsitzungen werden **beim Beenden gelöscht**, ohne Aktivität spätestens nach **7 Tagen**.
- Betrieb: **eine Instanz** (kein paralleler Testbetrieb). Der Vorlagenordner liegt bereits auf der NAS und wird
  über eine **Variable** eingebunden (`VORLAGEN_DIR`, schreibgeschützt). Port über `HOST_PORT`.
- Optionale Bausteine (Datensicherung, Offline/PWA, Einführungstour): **keine**.
- Image `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web`, Standard-Port nach außen **18946**.
- Druck-Bingo: 5×5 eine Karte je A4, 3×3/4×4 zwei Karten je A4. Web-Exporte nur als Download.

## Ziele

1. **Bingo als drittes Spiel**, gedruckt (Desktop-App, CLI, Web) und online mit
   einem gemeinsamen Link je Spielsitzung und individuellen Karten. [fest]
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

**Umgesetzt (2026-12-13):** `crates/tz-befehle` (gemeinsame Befehle), `crates/tz-web`
(axum, SQLite-Sitzungen, Zugangscode, SSE, Downloads), Umschaltung in `app/src/lib/api.ts` und
`lib/plattform.ts`, Telefon-Ansicht mit Reitern, Dockerfile mit Build-Probe, Compose,
`.env.example`, `docker-publish.yml` (auch aus dem Release in `build.yml` aufgerufen),
Dependabot. Abweichung: Der Windows-Release-Workflow ruft am Ende den Image-Bau auf, weil ein
vom Workflow angelegter Tag keine weiteren Workflows startet. Statt `PROJECT.md` stehen die
Festlegungen in `docs/ARCHITEKTUR.md`.

**Architektur** (Abweichungen vom Baukasten-Stack begründet in `docs/ARCHITEKTUR.md`)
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
- PC und Telefon: Der Druckgenerator ist für den PC gedacht; am Telefon zeigt er die Bereiche
  als Reiter. Online-Bingo ist für Telefone gebaut.

## Phase 3 - Online-Bingo

Festgelegt am 2026-12-13: **ein gemeinsamer Link** je Spielsitzung, temporäre Namen, Start
der Karten erst nach Bestätigung der Leitung, **mehrere Runden unter demselben Link**. [fest]

**Umgesetzt (2026-12-13):** Server `crates/tz-web/src/bingo.rs` + `db_bingo.rs` (Schema 2),
Seiten `app/src/bingo/` (Leitung, Teilnehmer), Start aus dem Spiele-Dialog („Online spielen…“).
Abweichungen: Live-Aktualisierung per **Long-Polling** statt SSE (Tokens im Header, Proxy-fest);
die Zeichen einer Runde sind eine **Teilmenge der beim Anlegen gewählten Zeichen** (neue Zeichen
= neue Spielsitzung); Bilder liegen als Data-URL in SQLite statt als Dateien; keine
Übersichts-PDF mit Einzel-Links (es gibt nur noch einen Link).

**Nach dem ersten Test (2026-12-13):** gleiche Namen werden unterschieden, der Joker zählt
nicht als Treffer, Markierungen höchstens so viele wie Ziehungen, Bingo nur mit vollständig
markierter und gezogener Reihe, Leitung sieht falsch markierte Felder, Meldungen als Fenster mit
Karte, Signalton und blinkendem Titel, Meldungen gelten je Runde, Warteraum erscheint sofort,
Synology-Dateien (`@eaDir`, `SYNOFILE_THUMB_*`, `#recycle`) fehlen im Katalog.

**Begriffe:** Eine **Spielsitzung** hat einen Teilnahme-Link und einen Leitungs-Link. In ihr
werden nacheinander mehrere **Runden** gespielt; jede Runde hat eigene Karten und Ziehungen.

**Ablauf**
1. **Spielsitzung anlegen** (nur mit Zugangscode): Zeichen auswählen (Katalog oder
   gespeicherter Spiel-Auftrag), Feldgröße, Joker, **Modus „vor Ort“ oder „verteilt“**.
   Die Leitung erhält den **Teilnahme-Link** (auch als QR-Code, groß anzeigbar, z.B. für den
   Beamer) und den **Leitungs-Link**.
2. **Beitreten:** Teilnehmer öffnen den Teilnahme-Link und geben einen **temporären Namen**
   ein (eindeutig in der Sitzung). Das Gerät bekommt ein Sitzungs-Cookie; danach warten sie im
   **Warteraum**.
3. **Leitung bestätigt:** Sie sieht die Namen live, kann Einträge entfernen (Tippfehler,
   Unbekannte) und bestätigt „Alle sind da“. Erst dann werden die **individuellen Karten**
   ausgelost (Startwert je Runde, keine doppelten Karten) und die Runde beginnt.
4. **Spielen:** Teilnehmer sehen ihre Karte (Grafiken), ein Tippen markiert ein Feld; die
   Markierung wird gespeichert. Die Leitung zieht per Knopf, der Server lost aus.
   - *vor Ort:* Der Name erscheint groß bei der Leitung; auf den Handys steht nur die Karte.
   - *verteilt:* Der gezogene Name und die bisherigen Ziehungen erscheinen auch auf den Handys.
5. **„Bingo!“-Knopf:** Gültig, wenn eine Reihe vollständig markiert ist und alle markierten
   Zeichen darin gezogen sind (Markierungen höchstens so viele wie Ziehungen). Die Leitung sieht Meldungen und Fortschritt je Teilnehmer live (SSE) und
   entscheidet, ob weitergespielt wird.
6. **Nächste Runde:** Die Leitung beendet die Runde und startet eine neue – gleicher Link,
   gleiche Teilnehmer, neue Karten. Feldgröße, Joker und Zeichenauswahl lassen sich zwischen
   den Runden ändern. [fest] Wer während einer Runde beitritt, wartet im Warteraum und
   spielt ab der nächsten Runde mit. [fest]
7. **Ende der Sitzung:** Die Leitung beendet die Sitzung; dann werden Sitzung, Teilnehmer,
   Runden, Karten und Ziehungen gelöscht und der Link ist ungültig. [fest]
   Ohne Aktivität: Löschen nach 7 Tagen. [fest]

**Wiederkommen und Gerätewechsel** [fest]: Nach Neuladen oder Schließen des Browsers
erkennt das Cookie den Teilnehmer, er sieht seine Karte wieder. Auf einem anderen Gerät
gibt er denselben Namen ein; das wird erst gültig, wenn die Leitung die Übernahme bestätigt
(sonst könnte jeder mit dem Link fremde Karten übernehmen).

**Datenmodell (SQLite)**
`sitzung` (id, modus, einstellungen-JSON, zeichen-JSON, status, angelegt, letzte_aktivitaet,
teilnahme_token_hash, leitung_token_hash) · `teilnehmer` (id, sitzung_id, name,
geraet_token_hash, status wartend/aktiv/entfernt) · `runde` (id, sitzung_id, nr, startwert,
feldgroesse, joker, status) · `karte` (runde_id, teilnehmer_id, felder-JSON, markierungen) ·
`ziehung` (runde_id, nr, zeichen_index, zeitpunkt) · `meldung` (runde_id, teilnehmer_id,
zeitpunkt, gueltig).

**Grafiken für Online-Karten:** Sie werden beim Anlegen der Sitzung einmal als PNG gerendert
und in der Datenbank abgelegt. Die Teilnehmer-Endpunkte geben nur die Grafiken
ihrer eigenen Sitzung heraus, nie den ganzen Vorlagenkatalog.

## Zugriff ohne Konten

Statt Benutzerkonten zwei Ebenen. Für die Teile der Baukasten-MUSS-Regel „Serverseitige
Sessions/Login“, die nicht passen, ist das eine bewusste Abweichung (festgehalten in
`docs/ARCHITEKTUR.md`). [fest: Zugangscode]

1. **Druckgenerator und „Spielsitzung anlegen“** (Zugriff auf alle Vorlagen und den Export):
   gemeinsamer Zugangscode (`ZUGANG_CODE` bzw. `ZUGANG_CODE_FILE`), serverseitige Sitzung
   (Token-Hash in SQLite, HttpOnly-Cookie), Sperre nach Fehlversuchen. **Umgesetzt in Phase 2.**
2. **Spielsitzungen über Links** (Fähigkeits-Links):
   - Zufällige Tokens mit mindestens 128 Bit; die Datenbank speichert nur Hashes, der
     Vergleich läuft in konstanter Zeit.
   - Der **Leitungs-Link** darf Teilnehmer bestätigen und entfernen, Runden starten und
     beenden, ziehen, Meldungen sehen und die Sitzung beenden.
   - Der **Teilnahme-Link** erlaubt nur das Beitreten mit Namen. Alles Weitere hängt am
     Geräte-Cookie des Teilnehmers: eigene Karte sehen und markieren, „Bingo“ melden.
     Weil der Link geteilt wird, ist die Bestätigung durch die Leitung die eigentliche
     Zugangskontrolle. Obergrenze für Teilnehmer je Sitzung (Vorschlag: 100) und
     Rate-Limit auf das Beitreten.
   - Jede Anfrage prüft, ob Cookie, Sitzung, Runde und Teilnehmer zusammenpassen. So gibt es
     keinen Zugriff über fremde IDs.
   - `Referrer-Policy: no-referrer` und `Cache-Control: private, no-store` auf den
     Bingo-Seiten.
   - Teilnehmer-Seiten brauchen keinen Zugangscode und sind über den Reverse-Proxy von
     außen erreichbar. [fest]

## Phase 4 - Dokumentation

`README.md` (Web-Version, Bingo, Screenshots), `ENTWICKLUNG.md` (Container-Build, Compose,
Release des Images), `docs/ARCHITEKTUR.md` (tz-web, Bingo-Kern), `docs/ROADMAP.md`,
`PROJECT.md` mit Festlegungen und begründeten Abweichungen, `CHANGELOG.md`, `CLAUDE.md`.

## Reihenfolge und Abhängigkeiten

Phase 1 → Phase 2 → Phase 3 → Phase 4. Phase 1 kann ich ohne die Web-Version umsetzen und
in einem eigenen PR nach `development` bringen. Phase 3 braucht Phase 2.
