# Betrieb mit Docker (Web-App und Spiele-App)

Zurück zur [Übersicht](README.md). Für Administratoren, z. B. auf einer Synology-NAS mit
**Dockhand**.

Es gibt zwei Container. Sie sind **unabhängig voneinander**: Jeder hat eigene Vorlagen, eigene
Daten und einen eigenen Zugangscode. Du kannst einen oder beide betreiben.

| | Web-App (Druckgenerator) | Spiele-App (Spiele-Server) |
|---|---|---|
| Wofür | Zeichen drucken im Browser, wahlweise mit Online-Bingo | Memory, Quiz, Bingo als PDF und Online-Bingo, **eigenständig** |
| Image | `ghcr.io/hopeman876/taktische-zeichen-druckgenerator-web` | `ghcr.io/hopeman876/taktische-zeichen-spiele` |
| Port (`HOST_PORT`) | 18946 | 18947 |
| Vorlage für Dockhand | [`deploy/druckgenerator/`](../../deploy/druckgenerator/) | [`deploy/spiele/`](../../deploy/spiele/) |

**Online-Bingo, wo?** Die Spiele-App bietet es immer an. In der Web-App ist es mit
`ONLINE_BINGO=true` eingeschaltet (Standard).

- Nur ein Container gewünscht: Web-App mit Online-Bingo.
- Bingo getrennt betreiben (kleiner Vorlagenordner, Zeichen-Sets): Spiele-App, und in der
  Web-App `ONLINE_BINGO=false`.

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
4. Auf dem Server prüfen: Web-App **?-Menü → „Schriften prüfen …“**, Spiele-App
   **Einstellungen → „Schriften prüfen…“**.

Ohne PC-App: Unter Windows liegen Schriften an zwei Stellen, beide kopieren:
`C:\Windows\Fonts` und `%LOCALAPPDATA%\Microsoft\Windows\Fonts` (nur für den Benutzer
installiert, z. B. Roboto Slab). Auf der Kommandozeile geht es auch mit
`tzdg schriften <Vorlagenordner> [--export <Zielordner>]`.

## Updates

- `:latest` wird zu jedem Release und alle zwei Wochen mit Sicherheitsupdates neu gebaut.
- `:development` wird bei jeder Änderung am Entwicklungszweig gebaut (nur zum Testen).
- Update: in Dockhand den Stack neu laden (mit `PULL_POLICY=always` holt er das neue Image).
  Alte Images gelegentlich aufräumen.
- Die Datenbank wird beim Start automatisch auf den neuen Stand gebracht.

## Datensicherung

Alles, was der Server speichert, liegt im **Datenordner** (`DATA_DIR`), z. B. mit Hyper
Backup sichern:

| Datei/Ordner | Inhalt |
|---|---|
| `tzdg-web.db` bzw. `tzdg-spiele.db` (SQLite, mit `-wal`/`-shm`) | Anmeldungen, Online-Bingo, Zeichen-Sets |
| `settings.json` | gemeinsame Einstellungen |
| `exporte/` | Exporte zum Herunterladen, werden nach 24 Stunden gelöscht (muss nicht gesichert werden) |

Für eine konsistente Sicherung der Datenbank den Container kurz anhalten.
Vorlagen- und Schriften-Ordner werden nur gelesen und separat gesichert.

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
| Schreibfehler im Datenordner | `chown -R 1000:1000 <DATA_DIR>` (bzw. `PUID`/`PGID` passend setzen) |
| Zeichen sehen anders aus als am PC | Schriften fehlen, siehe [Schriften](#schriften) |
| Bingo-Link geht nur im WLAN | `APP_URL` auf die öffentliche Adresse setzen |
| Image lässt sich nicht laden | Registry `ghcr.io` mit Token (`read:packages`) in Dockhand hinterlegen |
