# Druckgenerator und Spiele-Server auf der NAS

Neben der Windows-App gibt es zwei Container. Sie sind unabhängig voneinander; jeder hat eigene
Vorlagen, eigene Daten und einen eigenen Zugangscode.

**Online-Bingo** gibt es in beiden: im Spiele-Server immer, im Druckgenerator wahlweise
(`ONLINE_BINGO=true`, Standard). Wer nur einen Container betreiben möchte, nimmt den
Druckgenerator mit Online-Bingo. Wer Bingo getrennt betreiben will (kleiner Vorlagenordner,
Zeichen-Sets), nimmt den Spiele-Server und setzt im Druckgenerator `ONLINE_BINGO=false`.

| | Druckgenerator (Web) | Spiele-Server |
|---|---|---|
| Wofür | Zeichen drucken wie in der Desktop-App | Memory, Quiz und Bingo als PDF, Online-Bingo am Handy |
| Image | `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web` | `ghcr.io/hopeman876/taktische-zeichen-spiele` |
| Port (`HOST_PORT`) | 18946 | 18947 |
| Vorlagen für Dockhand | [`deploy/druckgenerator/`](../deploy/druckgenerator/) | [`deploy/spiele/`](../deploy/spiele/) |

## Einrichten (für beide gleich)

1. **Ordner auf der NAS** anlegen – am einfachsten mit den Befehlen aus
   [`deploy/ordner-anlegen.sh`](../deploy/ordner-anlegen.sh): Pfade anpassen und als root
   einfügen – in der Dockhand-Konsole (Benutzer root, ohne `sudo`) oder per SSH nach `sudo -i`.
   Die erste Zeile prüft, ob die Konsole die NAS-Ordner unter `/volume1` sieht. Kann ein Container Vorlagen oder Schriften nicht
   lesen, in der File Station Leserechte für alle geben. Im Einzelnen:
   - Datenordner (je Container ein eigener), per SSH dem Dienstkonto geben:
     `mkdir -p <Ordner> && chown -R 1000:1000 <Ordner>`
   - Vorlagenordner (Unterordner werden zu Kategorien). Für den Spiele-Server reicht ein
     kleiner Ordner mit den Zeichen, die in den Spielen vorkommen sollen.
   - Schriften-Ordner (siehe [Schriften](#schriften)). Beide Container können denselben nutzen.
2. In **Dockhand** einen Stack mit der `docker-compose.yml` aus dem passenden `deploy/`-Ordner
   anlegen und die Werte aus der `.env.example` daneben setzen. Pflicht sind:
   - **`ZUGANG_CODE`** – mindestens 8 Zeichen, z. B. mit `openssl rand -base64 12` erzeugen
   - **`DATA_DIR`**, **`VORLAGEN_DIR`**, **`SCHRIFTEN_DIR`** – die Ordner aus Schritt 1
3. Die Images liegen privat auf GHCR: In Dockhand die Registry `ghcr.io` mit einem
   GitHub-Token (Recht `read:packages`) hinterlegen.
4. Stack starten. Im LAN zum Testen `COOKIE_SECURE=false` setzen; für den Zugriff aus dem
   Internet einen **Reverse-Proxy mit HTTPS** davorschalten und `COOKIE_SECURE=true` lassen.

**Updates:** `:latest` wird zu jedem Release und alle zwei Wochen mit Sicherheitsupdates neu
gebaut, `:development` bei jeder Änderung am Entwicklungszweig. In Dockhand den Stack neu
laden; alte Images gelegentlich aufräumen.

## Schriften

Texte **in den Vorlagen** (z. B. „MTW“ in einem Fahrzeugzeichen) werden mit den Schriften aus
`SCHRIFTEN_DIR` gezeichnet. Fehlt eine Schrift, sieht das Zeichen anders aus als am PC.

- Unter Windows liegen Schriften an **zwei** Stellen – beide in den Schriften-Ordner kopieren:
  - `C:\Windows\Fonts`
  - `%LOCALAPPDATA%\Microsoft\Windows\Fonts` (Schriften, die nur „für den aktuellen Benutzer“
    installiert wurden, z. B. Roboto Slab)
- Danach den Container **neu starten** – Schriften werden beim Start geladen. Im Log steht dann
  z. B. „412 Schriftfamilien geladen“.
- Fehlt eine Schrift, meldet das Programm sie, auch wenn die Vorlage eine Ersatzschrift nennt:
  „Roboto Slab (ersetzt durch Arial)“ – in der Vorschau, im Export und im Log des Containers.

### Nur die benötigten Schriften (statt des ganzen Fonts-Ordners)

Ein kompletter Windows-Schriftenordner ist schnell 800 MB groß – gebraucht werden meist nur
wenige Schriften. So findest du sie:

1. In der **Desktop-App** im **?-Menü → „Schriften prüfen …“** öffnen. Die Liste zeigt jede
   Schrift, die in den Vorlagen vorkommt, ob sie vorhanden ist und aus welcher Datei sie stammt.
2. **„Benötigte Schriften exportieren…“** kopiert nur diese Dateien (plus
   `Schriften-Bericht.txt`) in einen Ordner. Diesen Ordner als `SCHRIFTEN_DIR` auf die NAS
   kopieren. Bitte die Lizenz der jeweiligen Schrift beachten.
3. Auf dem Server prüfen: im Druckgenerator ebenfalls **?-Menü → „Schriften prüfen …“**, im
   Spiele-Server **Einstellungen → „Schriften prüfen…“**. Dort lässt sich der Bericht
   herunterladen.

Für Admins gibt es dasselbe auf der Kommandozeile: `tzdg schriften <Vorlagenordner>
[--export <Zielordner>]`.

## Spiele-Server

Nach der Anmeldung mit dem Zugangscode öffnet sich direkt die Spieleseite (wie der Dialog
„Spiele…“ der Desktop-App): Spielart wählen, Zeichen auswählen (Ordner, Suche, Zufallsauswahl,
Namen korrigieren), dann **„Drucken (PDF erstellen)“** oder bei Bingo **„Online spielen…“**.

- **Zeichen-Sets:** Eine Auswahl lässt sich unter einem Namen speichern („Als Set
  speichern…“) und später wieder laden. Sets gelten für alle mit Zugangscode. Fehlt eine
  Vorlage später, wird sie beim Laden gemeldet und übersprungen.
- **Einstellungen:** Kartengröße und Seitenrand für Memory, Schrift der Namen. Feldgröße,
  Joker, Spielerkarten und Quiz-Spalten stehen direkt im Spiel.
- **`APP_URL`:** öffentliche Adresse hinter dem Reverse-Proxy (z. B. `https://spiele.example.org`).
  Teilnahme-Link und QR-Code nutzen sie; ohne Angabe die Adresse, unter der die Seite gerade
  aufgerufen wurde – im LAN also die IP der NAS. Die Leitungsseite warnt dann.
- Teilnehmer müssen die Adresse `/bingo` von außen erreichen können (ohne Zugangscode,
  geschützt durch den Link).

### Online-Bingo

1. Bingo wählen, Zeichen auswählen, Modus festlegen (**Vor Ort**: gezogene Zeichen nur bei der
   Spielleitung, z. B. am Beamer · **Verteilt**: auch auf allen Handys) und **„Online
   spielen…“** klicken. Es öffnet sich die Seite der Spielleitung – sie ist dein
   **Leitungs-Link**, also als Lesezeichen speichern. Gleichnamige Zeichen bekommen den
   Ordnernamen angehängt.
2. Die Teilnehmer öffnen den **gemeinsamen Teilnahme-Link** (oder scannen den QR-Code) und
   geben einen Namen ein. Konten oder den Zugangscode brauchen sie nicht.
3. Sind alle da, startet die Spielleitung die Runde (Feld 3 × 3 bis 5 × 5, Joker, Auswahl der
   Zeichen). Erst dann bekommt jeder seine **eigene Karte**.
4. Die Spielleitung zieht per Knopf, die Teilnehmer tippen ihre Felder an und melden
   **„Bingo!“**. Markieren lassen sich höchstens so viele Felder, wie Zeichen gezogen wurden.
   Gültig ist ein Bingo, wenn eine Reihe, Spalte oder Diagonale vollständig markiert ist und
   alle markierten Zeichen darin gezogen sind. Die Spielleitung bekommt jede Meldung als
   Fenster mit Signalton und der Karte (Gewinnreihe hervorgehoben).
5. Unter demselben Link lassen sich **beliebig viele Runden** spielen. Wer während einer Runde
   dazukommt, spielt ab der nächsten mit. Wechselt jemand das Gerät, bestätigt die
   Spielleitung die Übernahme seines Namens.
6. **„Spielsitzung beenden“** löscht alles; ohne Aktivität wird eine Spielsitzung nach 7 Tagen
   gelöscht.

## Druckgenerator (Web)

Bedienung wie die Desktop-App, am Telefon mit Reitern für Ordner, Vorlagen, Auftrag und
Vorschau. Exporte und Spiele-PDFs werden **heruntergeladen** (PDF bzw. ZIP) und bleiben
24 Stunden auf dem Server. Alle mit dem Zugangscode arbeiten mit denselben Einstellungen.

**Online-Bingo** (`ONLINE_BINGO=true`, Standard): im Dialog „Spiele…“ bei Bingo „Online
spielen…“ – Ablauf wie im Spiele-Server (siehe oben), mit den Vorlagen des Druckgenerators.
Dafür `APP_URL` setzen und `/bingo` von außen erreichbar machen. Mit `ONLINE_BINGO=false` gibt
es den Knopf und die Bingo-Seiten nicht.
