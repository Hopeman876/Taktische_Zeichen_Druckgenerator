# Plan: Eigenständiger Spiele-Server

Stand: 2026-12-14 · Status: **freigegeben und umgesetzt** (Vorschläge bestätigt)

Kennzeichnung: **[fest]** = von dir vorgegeben · **[Vorschlag]** = von mir, bitte bestätigen.

## Ausgangslage

Die Web-Version des Druckgenerators enthält seit PR #14 auch Online-Bingo. Das macht die
Einrichtung aufwendig. Für die Spiele werden außerdem nur wenige Vorlagen gebraucht. Ziel ist
deshalb eine saubere Trennung in zwei Anwendungen.

## Festlegungen (2026-12-14)

- **Zwei getrennte Images** im **selben Repository**. [fest]
  - Druckgenerator (Web): `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web`, Port 18946
  - Spiele-Server: `ghcr.io/hopeman876/taktische-zeichen-spiele`, Port **18947** [fest]
- Der Spiele-Server ist **eigenständig**: eigener Vorlagenordner (nur die Vorlagen für die
  Spiele), eigene Schriften, eigener Zugangscode. Keine Verbindung zum Druckgenerator. [fest]
- Er bietet **Online-Spiele und Druck-PDFs** (Memory, Quiz, Bingo). Online zunächst nur
  Bingo; weitere Online-Spiele sollen später nach und nach dazukommen. [fest]
- **Zeichenauswahl wie im Spiele-Dialog:** Ordner durchsuchen, einzeln anklicken,
  Zufallsauswahl aus Ordnern, Namen korrigieren, Warnung bei doppelten Namen. [fest]
- **Benannte Zeichen-Sets** (z. B. „Grundausbildung“) werden auf dem Spiele-Server
  gespeichert und lassen sich wiederverwenden. [fest]
- Die **Desktop-App bleibt unverändert** (Memory, Quiz, Druck-Bingo als PDF). [fest]
- Die **Web-Version des Druckgenerators verliert Online-Bingo**; die Druck-Spiele bleiben. [fest]
- **Schriften-Prüfung verschärfen:** Warnung, sobald die zuerst genannte Schrift einer
  Vorlage fehlt (auch wenn eine Ersatzschrift aus der Vorlage greift) – in Desktop und Web. [fest]

## Aufbau im Repository

| Teil | Inhalt |
|---|---|
| `crates/tz-core` | unverändert: Rendering, Spiele, Bingo-Logik (Auslosung, Gewinnprüfung) |
| `crates/tz-befehle` | gemeinsame Befehle (Vorschau, Miniaturen, Spiele) – nutzen Desktop und beide Server |
| **neu:** `crates/tz-server` | gemeinsame Server-Bausteine aus `tz-web` herausgelöst: Konfiguration, Zugangscode und Sitzungen, SQLite mit Migrationen, Sicherheits-Header, Healthcheck/Selbsttest, Downloads, Aufräumen |
| `crates/tz-web` | Druckgenerator im Browser, ohne Online-Bingo |
| **neu:** `crates/tz-spiele` | Spiele-Server: Katalog, Zeichenauswahl, Sets, Druck-PDFs, Online-Bingo (Code aus `tz-web/src/bingo.rs` wandert hierher) |
| `app/src` | eine Oberfläche, **zwei Einstiege**: `index.html` (Druckgenerator) und `spiele.html` (Spiele-Server). Gemeinsame Bausteine: Vorlagen-Raster, Miniaturen, Zufallsauswahl, Namensprüfung, Bingo-Seiten |
| Docker | ein Dockerfile mit zwei Zielen (`--target web`, `--target spiele`) [Vorschlag], zwei Compose-Vorlagen unter `deploy/` [Vorschlag], ein Workflow baut beide Images |

## Spiele-Server

**Für die Spielleitung** (mit Zugangscode)
1. Anmelden → Startseite „Spiele“ mit Spielart (Memory, Quiz, Bingo).
2. Zeichen auswählen wie im Spiele-Dialog des Druckgenerators, oder ein **gespeichertes Set**
   laden. Die Auswahl lässt sich als Set speichern, umbenennen und löschen.
3. Entweder **„Drucken (PDF)“** (Download wie in der Web-Version) oder bei Bingo
   **„Online spielen…“**: Spielsitzung anlegen und Leitungsseite öffnen.
4. Online-Bingo läuft unverändert wie bisher (Teilnahme-Link, QR-Code, Warteraum, Runden,
   Meldungs-Fenster, Beamer-Ansicht).

**Für Teilnehmer:** unverändert – gemeinsamer Link, kein Zugangscode.

**Einstellungen der Druck-PDFs** [Vorschlag]: Die Spiele brauchen Kartengröße, Schrift und
Bingo-Optionen aus `DruckConfig`. Der Spiele-Server bekommt dafür einen eigenen, kleinen
Einstellungsdialog (nur die Werte, die Spiele betreffen), gespeichert im Datenordner.

**Daten (SQLite im Datenordner):** Sitzungen der Anmeldung, Zeichen-Sets (Name, Liste aus
relativem Pfad + Name auf der Karte), Bingo-Spielsitzungen wie bisher.
Sets speichern Pfade **relativ** zum Vorlagenordner; fehlt eine Datei später, wird sie beim
Laden gemeldet und übersprungen. [Vorschlag]

**Variablen**

| Variable | Bedeutung |
|---|---|
| `ZUGANG_CODE` | Zugangscode der Spielleitung (Pflicht) |
| `DATA_DIR` | Datenordner (Pflicht, Bind-Mount) |
| `VORLAGEN_DIR` | Vorlagen für die Spiele (Pflicht, nur lesend) |
| `SCHRIFTEN_DIR` | Schriften (**Pflicht**, nur lesend; kann derselbe Ordner wie beim Druckgenerator sein) [fest] |
| `APP_URL` | öffentliche Adresse für Teilnahme-Links und QR-Codes |
| `HOST_PORT` | Standard 18947 |
| übrige | wie beim Druckgenerator (`COOKIE_SECURE`, `PROXY_VERTRAUEN`, `PUID`/`PGID`, …) |

## Schriften

Ursache der Abweichungen auf der NAS (wahrscheinlich): Vorlagen nennen eine Ersatzschrift
mit (z. B. `font-family="Roboto Slab, Arial"`). Fehlt die erste, greift still die zweite, und
die Prüfung meldet nichts. Schriften, die unter Windows nur für den Benutzer installiert sind,
liegen in `%LOCALAPPDATA%\Microsoft\Windows\Fonts`, nicht in `C:\Windows\Fonts`.

- Prüfung: Warnung „Roboto Slab fehlt, ersetzt durch Arial“, sobald die erste Schrift fehlt.
- Doku: Beide Windows-Ordner kopieren; nach dem Kopieren Container neu starten.
- Beim Start schreibt der Server die Anzahl geladener Schriften ins Log. [Vorschlag]

## Reihenfolge

1. **Schriften-Prüfung** verschärfen (klein, sofort nützlich, auch für den Druckgenerator).
2. **`tz-server`** aus `tz-web` herauslösen (keine sichtbare Änderung; Tests müssen grün bleiben).
3. **`tz-spiele`** mit Anmeldung, Katalog, Zeichenauswahl, Druck-PDFs und Online-Bingo;
   Oberfläche `spiele.html`; Dockerfile, Compose, Workflow; Browser-Test PC und Handy.
4. **Zeichen-Sets** (speichern, laden, umbenennen, löschen).
5. **Online-Bingo aus `tz-web` entfernen**, Doku (README, ENTWICKLUNG, ARCHITEKTUR, ROADMAP,
   eigene Seite für den Spiele-Server), `PLAN-WEB-BINGO.md` als abgeschlossen markieren.

Jeder Schritt wird einzeln geprüft; Commit und Push nur nach Rückfrage. Am Ende ein PR nach
`development`.

## Umsetzung (2026-12-14)

Alle Schritte umgesetzt. Ergänzungen: `SCHRIFTEN_DIR` ist in beiden Compose-Vorlagen Pflicht
(der frühere Standard `./schriften` existiert in Dockhand nicht und verhinderte den Start).
Der Spiele-Dialog hat am Telefon Reiter (Vorlagen, Auswahl, Vorschau), weil „Zufällig“ und
„Mischen“ sonst aus dem sichtbaren Bereich rutschten. Unbekannte `/api/…`-Adressen antworten
mit 404 statt der Startseite.

## Offene Punkte (erledigt)

- Dockerfile: ein Dockerfile mit zwei Zielen statt zwei Dateien. Grund:
  Frontend und Rust werden nur einmal gebaut. [Vorschlag]
- Gibt es für weitere Online-Spiele (Memory, Quiz) schon Vorstellungen? Das beeinflusst, wie
  allgemein die Spielsitzung im Server angelegt wird. Vorschlag: Datenmodell jetzt schon mit
  einer Spielart je Sitzung, aber nur Bingo umsetzen.
