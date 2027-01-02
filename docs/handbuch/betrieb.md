# Betrieb mit Docker (Web-App und Spiele-App)

Zurück zur [Übersicht](README.md). Für Administratoren, z. B. auf einer Synology-NAS mit
**Dockhand**.

Es gibt zwei Container. Sie sind **unabhängig voneinander**: Jeder hat eigene Vorlagen, eigene
Daten und einen eigenen Zugangscode. Du kannst einen oder beide betreiben.

| | Web-App (Druckgenerator) | Spiele-App (Spiele-Server) |
|---|---|---|
| Wofür | Zeichen drucken im Browser, wahlweise mit Online-Bingo, Online-Schiffe-versenken und Online-Memory | Memory, Schiffe versenken, Bingo als PDF und alle drei Online-Spiele, **eigenständig** |
| Image | `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web` | `ghcr.io/hopeman876/taktische-zeichen-spiele` |
| Port (`HOST_PORT`) | 18946 | 18947 |
| Vorlage für Dockhand | [`deploy/druckgenerator/`](../../deploy/druckgenerator/) | [`deploy/spiele/`](../../deploy/spiele/) |

**Online-Spiele, wo?** Die Spiele-App bietet Online-Bingo, Online-Schiffe-versenken und Online-Memory immer an.
In der Web-App sind sie mit `ONLINE_BINGO=true`, `ONLINE_SCHIFFE=true` bzw. `ONLINE_MEMORY=true` eingeschaltet (Standard).

- Nur ein Container gewünscht: Web-App mit Online-Bingo.
- Bingo getrennt betreiben (kleiner Vorlagenordner, Zeichen-Sets): Spiele-App, und in der
  Web-App `ONLINE_BINGO=false`, `ONLINE_SCHIFFE=false` und `ONLINE_MEMORY=false`.

Für den Betrieb brauchst du nur den Ordner [`deploy/`](../../deploy/). Das `Dockerfile` im
Hauptordner ist die Bauanleitung der Images.

## Einrichten in vier Schritten

1. **Ordner auf der NAS anlegen.** Am einfachsten mit den Befehlen aus
   [`deploy/ordner-anlegen.sh`](../../deploy/ordner-anlegen.sh): Pfade anpassen und als root
   einfügen (Dockhand-Konsole mit Benutzer root, oder per SSH nach `sudo -i`).
   - **Datenordner**, je Container ein eigener, gehört dem Dienstkonto:
     `mkdir -p <Ordner> && chown -R 1000:1000 <Ordner>`
   - **Vorlagenordner** (Unterordner werden zu Kategorien). Für die Spiele-App reicht ein
     kleiner Ordner mit den Zeichen für die Spiele.
   - **Schriften-Ordner** (siehe [Schriften](#schriften)). Beide Container können denselben
     nutzen.

   Kann ein Container Vorlagen oder Schriften nicht lesen: in der File Station Leserechte für
   alle geben.
2. **Stack anlegen:** In Dockhand einen Stack mit der `docker-compose.yml` aus dem passenden
   `deploy/`-Ordner anlegen und die Werte aus der `.env.example` daneben übernehmen (oder die
   Datei als `.env` neben die `docker-compose.yml` legen).
3. **Registry hinterlegen:** Die Images liegen privat auf GHCR. In Dockhand die Registry
   `ghcr.io` mit einem GitHub-Token (Recht `read:packages`) eintragen.
4. **Starten.** Zum Testen im LAN `COOKIE_SECURE=false` setzen. Für den Zugriff aus dem Internet
   einen [Reverse-Proxy mit HTTPS](#reverse-proxy-und-zugriff-aus-dem-internet) davorschalten und
   `COOKIE_SECURE=true` lassen.

Danach die Adresse aufrufen und mit dem Zugangscode anmelden. Bedienung:
[Web-App](web-app.md), [Spiele-App](spiele-app.md).

## Einstellungen (Umgebungsvariablen)

Pflicht:

| Variable | Bedeutung |
|---|---|
| `ZUGANG_CODE` | gemeinsamer Zugangscode, mindestens 8 Zeichen, z. B. `openssl rand -base64 12`. Alternativ `ZUGANG_CODE_FILE` mit dem Pfad zu einer Datei (Docker-Secret) |
| `DATA_DIR` | Datenordner auf der NAS (Datenbank, Einstellungen, Exporte) |
| `VORLAGEN_DIR` | Vorlagenordner, wird nur gelesen |
| `SCHRIFTEN_DIR` | Schriften der Vorlagen (TTF/OTF), wird nur gelesen |

Optional (Standardwert in Klammern):

| Variable | Bedeutung |
|---|---|
| `ONLINE_BINGO` | nur Web-App: Online-Bingo anbieten (`true`) |
| `ONLINE_SCHIFFE` | nur Web-App: Online-Schiffe-versenken anbieten (`true`) |
| `ONLINE_MEMORY` | nur Web-App: Online-Memory anbieten (`true`) |
| `APP_URL` | öffentliche Adresse hinter dem Reverse-Proxy, z. B. `https://spiele.example.org`, für Bingo-Links und QR-Codes. Leer: die gerade aufgerufene Adresse |
| `APP_NAME` | Anzeigename („Taktische Zeichen Druckgenerator“ bzw. „Taktische Zeichen Spiele“) |
| `APP_TIMEZONE` | Zeitzone (`Europe/Berlin`) |
| `HOST_PORT` | Port auf der NAS (18946 bzw. 18947) |
| `COOKIE_SECURE` | Anmelde-Cookie nur über HTTPS (`true`). `false` nur zum Testen im LAN |
| `PROXY_VERTRAUEN` | Client-Adresse aus `X-Forwarded-For` des Proxys lesen (`false`). Nur einschalten, wenn der Port ausschließlich über den Proxy erreichbar ist |
| `SESSION_MAX_AGE_HOURS` | Dauer einer Anmeldung in Stunden (48) |
| `PUID`, `PGID` | Kennung, unter der der Container läuft (1000) |
| `MEM_LIMIT`, `PIDS_LIMIT` | Obergrenzen für Speicher und Prozesse (`1g`, 256) |
| `HEALTHCHECK_INTERVAL` | Abstand der Selbstprüfung (`2m`, damit die Festplatten schlafen können) |
| `IMAGE`, `PULL_POLICY` | Image und Abrufverhalten (`…:latest`, `always`) |

## Reverse-Proxy und Zugriff aus dem Internet

- Den Container nur über einen **Reverse-Proxy mit HTTPS** aus dem Internet erreichbar machen
  und `COOKIE_SECURE=true` lassen.
- **`APP_URL`** auf die öffentliche Adresse setzen. Sonst enthalten Teilnahme-Link und QR-Code
  die LAN-Adresse; die Leitungsseite warnt dann, dass der Link nur im selben WLAN funktioniert.
- **Online-Bingo:** Die Teilnehmer brauchen die Seite `/bingo` von außen, ohne Zugangscode
  (geschützt durch den geheimen Link).
- Die Bingo-Seiten warten bis zu 25 Sekunden auf Neuigkeiten. Der Proxy darf Anfragen daher
  nicht früher abbrechen.
- **`PROXY_VERTRAUEN=true`** nur, wenn der Port nicht direkt aus dem Netz erreichbar ist. Dann
  gilt die Sperre nach 10 falschen Zugangscodes je Client und nicht für alle gemeinsam.

## Schriften

Texte **in den Vorlagen** (z. B. „MTW“) werden mit den Schriften aus `SCHRIFTEN_DIR`
gezeichnet. Fehlt eine Schrift, sieht das Zeichen anders aus als am PC.

**Nur die benötigten Schriften kopieren** (statt des ganzen, oft 800 MB großen
Windows-Schriftenordners):

1. In der **PC-App** **?-Menü → „Schriften prüfen …“** öffnen.
2. **„Benötigte Schriften exportieren…“** kopiert nur diese Dateien plus
   `Schriften-Bericht.txt` in einen Ordner. Diesen Ordner als `SCHRIFTEN_DIR` auf die NAS
   kopieren. Bitte die Lizenz der jeweiligen Schrift beachten.
3. Container **neu starten**, Schriften werden beim Start geladen. Im Log steht dann z. B.
   „412 Schriftfamilien geladen“.
4. Auf dem Server prüfen: in Web-App und Spiele-App über **?-Menü → „Schriften prüfen …“**.

Ohne PC-App: Unter Windows liegen Schriften an zwei Stellen, beide kopieren:
`C:\Windows\Fonts` und `%LOCALAPPDATA%\Microsoft\Windows\Fonts` (nur für den Benutzer
installiert, z. B. Roboto Slab). Auf der Kommandozeile geht es auch mit
`tzdg schriften <Vorlagenordner> [--export <Zielordner>]`.

## Updates

- `:latest` wird zu jedem Release und jede Woche mit Sicherheitsupdates neu gebaut.
- `:development` wird bei jeder Änderung am Entwicklungszweig und jede Woche mit
  Sicherheitsupdates gebaut (nur zum Testen).
- Update: in Dockhand den Stack neu laden (mit `PULL_POLICY=always` holt er das neue Image).
  Alte Images gelegentlich aufräumen.
- Die Images enthalten nur das Nötigste: In der Container-Konsole (Shell `/bin/sh`) gibt es keine
  Befehle wie `ls` oder `cat`. Dateien im Datenordner über File Station oder SSH ansehen.
- Die Datenbank wird beim Start automatisch auf den neuen Stand gebracht.

## Datensicherung

Alles, was der Server speichert, liegt im **Datenordner** (`DATA_DIR`):

| Datei/Ordner | Inhalt | Sichern? |
|---|---|---|
| `sicherung/tzdg-web.db` bzw. `sicherung/tzdg-spiele.db` | konsistente Sicherungskopie der Datenbank | **ja** |
| `settings.json` | gemeinsame Einstellungen | **ja** |
| `projekte/` (nur Web-App) | dauerhaft gespeicherte Projekte (`*.tzdg.json`), nicht in der Datenbank | **ja** |
| `uebersichten/` (nur Web-App) | dauerhaft gespeicherte Übersichten für Sortierkoffer (`*.tzdg-uebersicht.json`) | **ja** |
| `tzdg-web.db` bzw. `tzdg-spiele.db` (mit `-wal`/`-shm`) | laufende Datenbank: Anmeldungen, Online-Bingo, Zeichen-Sets | nein |
| `…-vor-wiederherstellung.db` | alte Datenbank nach einer Wiederherstellung | nein |
| `wiederherstellen/` | Ablage für eine Wiederherstellung, normalerweise leer | nein |
| `exporte/` | Exporte zum Herunterladen, werden nach 24 Stunden gelöscht | nein |

**So funktioniert die Sicherungskopie:** Der Server schreibt beim Start und danach jede
Stunde (`SICHERUNG_STUNDEN`, `0` = aus) eine Kopie der Datenbank nach `sicherung/`. Die
Kopie entsteht im laufenden Betrieb und ist trotzdem in sich stimmig, der Container muss
nicht angehalten werden. Sie ist immer **eine** Datei mit **gleichem Namen**. Hat sich
seit der letzten Kopie nichts geändert, bleibt die Datei unberührt. Ältere Stände hebt
nicht der Server auf, sondern Hyper Backup.

Die laufende Datenbank selbst nicht sichern: Hyper Backup kopiert die Hauptdatei und die
`-wal`-Datei nacheinander, die Sicherung kann dann unvollständig sein. Außerdem ändern
sich diese Dateien laufend und würden die Sicherung unnötig wachsen lassen.

### Hyper Backup einrichten

1. Sicherungsaufgabe anlegen bzw. die vorhandene bearbeiten.
2. Bei den Quellordnern nur auswählen:
   - `…/data/sicherung/`
   - `…/data/settings.json`
   - `…/data/projekte/` (nur Web-App; entsteht mit dem ersten gespeicherten Projekt)
   - `…/data/uebersichten/` (nur Web-App; entsteht mit der ersten gespeicherten Übersicht)

   Alles andere im Datenordner abwählen. Vorlagen- und Schriften-Ordner werden nur gelesen
   und separat gesichert.
3. Zeitplan nach Wunsch, z. B. täglich nachts. Da die Kopie stündlich aktualisiert wird,
   sichert Hyper Backup höchstens den Stand der letzten Stunde.
4. Bei der Rotation (z. B. „Smart Recycle“) die Zahl der Versionen begrenzen. Weil sich nur
   eine kleine Datei ändert und unveränderte Teile dedupliziert werden, wächst die
   Sicherung pro Version nur um die geänderten Blöcke.

Eine Kopie sofort anlegen, z. B. vor einem Update (Dockhand-Konsole des Containers):

```sh
/app/tz-web sicherung      # Spiele-Server: /app/tz-spiele sicherung
```

### Wiederherstellen

1. In Hyper Backup die gewünschte Version von `sicherung/tzdg-web.db` (bzw.
   `tzdg-spiele.db`) auswählen und in den Ordner `…/data/wiederherstellen/` kopieren.
   Der Dateiname muss gleich bleiben, und in dem Ordner darf nur diese eine Datei liegen.
2. Container neu starten.
3. Der Server prüft die Datei beim Start: lesbar, unbeschädigt, von diesem Server und nicht
   von einer neueren App-Version. Dann legt er die bisherige Datenbank als
   `tzdg-web-vor-wiederherstellung.db` beiseite, setzt die Sicherung ein und leert
   `wiederherstellen/`. Das Log zeigt beides an. Ältere Sicherungen werden automatisch auf
   den aktuellen Stand gebracht.
4. Passt die Datei nicht, startet der Container nicht und das Log nennt den Grund. Die
   bisherige Datenbank bleibt dabei unverändert. Datei aus `wiederherstellen/` entfernen
   oder austauschen und neu starten.

**Projekte und Übersichten:** Die Dateien aus `projekte/` und `uebersichten/` einfach zurückkopieren, ein
Neustart ist nicht nötig. Sie erscheinen sofort in den Listen der Web-App. Nicht mehr benötigte Dateien
löschst du dort über die File Station, eine Löschfunktion gibt es in der Web-App nicht.

`settings.json` stellt man einfach durch Zurückkopieren in den Datenordner wieder her
(Container danach neu starten). Fehlen in der File Station die Schreibrechte für den
Datenordner, als root kopieren und danach `chown 1000:1000 <Datei>` ausführen (bzw. die
Werte von `PUID`/`PGID`).

## Prüfen und Fehlersuche

- **Gesundheitsstatus:** Docker prüft den Container selbst (Healthcheck, Standard alle 2
  Minuten). Von außen liefert `GET /api/health` `{"status":"ok", …}` mit der Version.
- **Log** in Dockhand ansehen: Start, geladene Schriften, fehlende Schriften und Fehler.
- Häufige Ursachen:

| Problem | Lösung |
|---|---|
| Container startet nicht, Meldung zum Zugangscode | `ZUGANG_CODE` setzen, mindestens 8 Zeichen |
| Anmeldung klappt im LAN nicht | über `http://` getestet? Dann `COOKIE_SECURE=false` |
| Keine Vorlagen sichtbar oder Container „unhealthy“ | `VORLAGEN_DIR` prüfen (der Healthcheck schlägt fehl, wenn der Ordner fehlt), Leserechte in der File Station geben |
| Container startet nach Wiederherstellung nicht | Log lesen, Datei in `wiederherstellen/` entfernen oder austauschen, siehe [Wiederherstellen](#wiederherstellen) |
| Schreibfehler im Datenordner | `chown -R 1000:1000 <DATA_DIR>` (bzw. `PUID`/`PGID` passend setzen) |
| Zeichen sehen anders aus als am PC | Schriften fehlen, siehe [Schriften](#schriften) |
| Bingo-Link geht nur im WLAN | `APP_URL` auf die öffentliche Adresse setzen |
| Image lässt sich nicht laden | Registry `ghcr.io` mit Token (`read:packages`) in Dockhand hinterlegen |
