# Web-App (Druckgenerator im Browser)

Zurück zur [Übersicht](README.md). Einrichtung des Containers: [Betrieb mit Docker](betrieb.md).

Die Web-App ist der Druckgenerator der [PC-App](pc-app.md) im Browser. Bedienung, Modi,
Einstellungen und Export sind gleich. Hier stehen nur die Unterschiede.

> Die Bilder in diesem Kapitel zeigen schlichte Beispielzeichen, keine echten taktischen Zeichen.

<p align="center">
  <img src="../bilder/web_hauptansicht.png" alt="Web-App im Browser mit Vorlagen, Projekt und Vorschau" width="900">
</p>

## Anmelden

1. Die Adresse aufrufen, die dein Administrator eingerichtet hat (im LAN z. B.
   `http://<NAS-IP>:18946`).
2. Den gemeinsamen **Zugangscode** eingeben.
3. Zum Beenden oben **„Abmelden“**. Ohne Abmelden endet die Anmeldung nach 48 Stunden
   (einstellbar).

Nach 10 falschen Codes sperrt der Server weitere Versuche von dieser Adresse, bis 15 Minuten
seit dem ersten Fehlversuch vergangen sind.

## Unterschiede zur PC-App

| Thema | Web-App |
|---|---|
| Vorlagen | fest vom Server (`VORLAGEN_DIR`), kein „Vorlagenordner…“ |
| Export | wird nach dem Export **heruntergeladen** (PDF bzw. ZIP) und bleibt 24 Stunden auf dem Server |
| Startseite | zusätzlich **„Online spielen“**, falls ein Online-Spiel eingeschaltet ist |
| Projekte | liegen dauerhaft auf dem Server, siehe [Projekte auf dem Server](#projekte-auf-dem-server) |
| Zeichen-Sets | liegen auf dem Server und gelten für alle mit dem Zugangscode |
| Übersichten | ebenso, siehe [Übersichten auf dem Server](#übersichten-auf-dem-server) |
| Einstellungen | gelten für **alle**, die mit dem Zugangscode arbeiten |
| Schriften | nur die Schriften im `SCHRIFTEN_DIR` des Servers |
| Online-Bingo | auf der Startseite unter **„Online spielen“**, falls der Administrator es eingeschaltet hat |
| Touren | zusätzlich **Online-Bingo**, **Online-Memory** und **Schiffe versenken online**, sie starten beim ersten „Online spielen“ auf der Startseite. Gesehene Touren merkt sich der **Browser**, jede Person sieht sie also auf ihrem Gerät |

## Projekte auf dem Server

**„Projekt speichern…“** legt das Projekt unter einem Namen auf dem Server ab. Auch jeder Export
speichert sein Projekt dort. **„Projekt öffnen…“** und **[Sortierkoffer
beschriften](pc-app.md#sortierkoffer-beschriften)** zeigen alle gespeicherten Projekte mit Suche,
Vorschaubildern und Datum. Die Liste ist für **alle** mit dem Zugangscode dieselbe.

- Mit **„Datei hochladen…“** kommen Projektdateien von deinem Gerät dazu, z. B. aus der PC-App. Auch ein
  [Zeichen-Set](pc-app.md#zeichen-sets-und-projekte) geht, daraus entsteht ein neues Projekt.
- „Als Datei herunterladen“ beim Speichern gibt dir das Projekt als Datei.
- Löschen kann Projekte nur der Administrator, direkt im Ordner `projekte` auf dem Server
  ([Betrieb](betrieb.md#datensicherung)).

## Übersichten auf dem Server

Übersichten für **[Sortierkoffer](pc-app.md#sortierkoffer-beschriften)** liegen genauso auf dem Server:

- **„Übersicht speichern…“** legt sie unter einem Namen ab. „Als Datei herunterladen“ gibt sie dir als Datei.
  **Strg + S** speichert eine schon benannte Übersicht ohne Rückfrage, außer jemand anderes hat sie
  inzwischen geändert.
- **„Übersicht öffnen…“** zeigt alle gespeicherten Übersichten mit Suche. Mit **„Datei hochladen…“**
  kommen Übersichtsdateien von deinem Gerät dazu.
- Auf der Startseite wählst du unter „Sortierkoffer beschriften“, ob du die zuletzt bearbeitete
  Übersicht fortsetzt, eine gespeicherte öffnest oder neu beginnst.

Ungespeicherte Änderungen merkt sich nur der Browser auf deinem Gerät. Ein Export legt die Übersicht
**nicht** in die Liste, dafür gibt es „Übersicht speichern…“. Löschen kann sie nur der Administrator im
Ordner `uebersichten`.

## Am Telefon

Bei schmalen Bildschirmen (unter 760 px) zeigt die Web-App vier Reiter statt der
nebeneinanderliegenden Bereiche: **Ordner**, **Vorlagen**, **Projekt**, **Vorschau**.

<p align="center">
  <img src="../bilder/web_telefon.png" alt="Web-App am Telefon mit Reitern" width="300">
</p>

Tippst du eine Vorlage an, öffnet sich die Vorschau. Nach „Hinzufügen“ geht es zurück zu den Vorlagen.
Für mehrere Zeichen tippst du auf das Kästchen oben links auf einer Kachel. Danach genügt es, weitere
Kacheln anzutippen; unten fügst du alle gemeinsam hinzu.

Beim **Sortierkoffer beschriften** steht am Telefon das Blatt oben. Tippe auf eine Zelle, darunter
erscheinen die passenden Knöpfe, z. B. „Zeichen einsetzen“ oder „Verschieben“. Projekte, Export und
alles Weitere findest du unter **„Menü“**.

## Online-Bingo

Ist Online-Bingo eingeschaltet (`ONLINE_BINGO=true`, Standard), wählst du auf der Startseite
**„Online spielen“** und danach die Zeichen. Unten startet **„Online spielen…“** das Spiel. Der Ablauf ist derselbe wie in der Spiele-App:
[Online-Bingo](spiele-app.md#online-bingo). Es werden die Vorlagen der Web-App verwendet.

Wer Bingo lieber getrennt betreibt, nimmt die [Spiele-App](spiele-app.md) und schaltet es in
der Web-App ab.

## Online-Schiffe-versenken

Ist es eingeschaltet (`ONLINE_SCHIFFE=true`, Standard), startest du es genauso über
**„Online spielen“** auf der Startseite. Ablauf: [Online-Schiffe-versenken](spiele-app.md#online-schiffe-versenken).

## Online-Memory

Ist es eingeschaltet (`ONLINE_MEMORY=true`, Standard), startest du es ebenfalls über
**„Online spielen“** auf der Startseite. Ablauf und Bilder statt Namen: [Online-Memory](spiele-app.md#online-memory).
Web-App und Spiele-App speichern ihre hinterlegten Bilder getrennt.
