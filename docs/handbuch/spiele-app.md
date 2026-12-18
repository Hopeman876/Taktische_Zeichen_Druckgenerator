# Spiele-App (Spiele-Server)

Zurück zur [Übersicht](README.md). Einrichtung des Containers: [Betrieb mit Docker](betrieb.md).

Die Spiele-App läuft **eigenständig**: eigener Container, eigener kleiner Vorlagenordner, eigener
Zugangscode. PC-App oder Web-App werden dafür nicht gebraucht. Sie bietet **Memory**, **Quiz** und
**Bingo** als Druckbögen und **Online-Bingo** am Handy.

> Die Bilder in diesem Kapitel zeigen schlichte Beispielzeichen, keine echten taktischen Zeichen.

Wer was braucht:

| Rolle | braucht | Kapitel |
|---|---|---|
| Ausbilder / Spielleitung | Adresse und Zugangscode | [Spiele drucken](#spiele-drucken), [Online-Bingo](#online-bingo) |
| Teilnehmer beim Online-Bingo | nur den Teilnahme-Link oder QR-Code | [Für Teilnehmer](#für-teilnehmer) |

## Anmelden

Adresse aufrufen (im LAN z. B. `http://<NAS-IP>:18947`), Zugangscode eingeben. Danach öffnet
sich direkt die Spieleseite.

Beim ersten Besuch führt eine kurze **Einführungstour** durch die Spieleseite: Spielart, Auswahl,
Zeichen-Sets, Drucken, Online-Bingo mit Spielsitzungen und Einstellungen. Der Knopf **„Tour“**
oben startet sie jederzeit wieder. Ob sie schon gesehen wurde, merkt sich jeder Browser selbst.

<p align="center">
  <img src="../bilder/spiele_tour.png" alt="Einführungstour der Spiele-App beim Schritt Zeichen-Sets" width="800">
</p>

## Spiele drucken

<p align="center">
  <img src="../bilder/spiele_auswahl.png" alt="Spiele-App: Zeichen auswählen, Namen korrigieren, Vorschau der Druckbögen" width="900">
</p>

1. **Spielart wählen:** Memory, Quiz oder Bingo.
2. **Zeichen auswählen:** links Ordner öffnen oder suchen und Zeichen anklicken. Oder
   **„Zufällig auswählen“**: Ordner ankreuzen, Anzahl vorgeben, rein zufällig oder gleichmäßig
   über die Ordner verteilt.
3. **Namen prüfen:** Der Name auf der Karte lässt sich korrigieren (leer = Dateiname).
4. **Reihenfolge:** mischen oder per Ziehen bzw. Alt + ↑/↓ verschieben.
5. **Vorschau prüfen:** rechts erscheinen die Druckbögen. Klick vergrößert eine Seite.
6. **„Drucken (PDF erstellen)“**: Das PDF wird heruntergeladen. In tatsächlicher Größe (100 %)
   drucken.

Die App weist darauf hin, wenn für ein Spiel zu wenige oder zu viele Zeichen gewählt sind.

| Spiel | Ergebnis | Standard |
|---|---|---|
| **Memory** | je Zeichen eine Karte mit Grafik und eine mit dem Namen | 40 Zeichen, Karten 50 mm |
| **Quiz** | A4 quer, Raster mit Spalten A, B, C … und Zeilennummern; je Seite eine Quiz- und eine Lösungsseite | 32 Zeichen, 8 Spalten |
| **Bingo** | Spielerkarten mit Grafiken, Ziehkarten mit Namen, Kontrollliste für die Spielleitung | 5 × 5 mit Joker, 10 Spielerkarten |

**Bingo nachdrucken:** Gleicher **Startwert** und gleiche Auswahl ergeben dieselben Karten.
„Neu würfeln“ lost andere Karten aus.

### Zeichen-Sets

Eine Auswahl lässt sich mit **„Als Set speichern…“** unter einem Namen ablegen (z. B.
„Grundausbildung“) und später über **„Set laden“** wieder holen. **„Sets verwalten…“** zeigt
alle gespeicherten Sets zum **Umbenennen** und **Löschen**, ohne dass du sie vorher laden musst.
Sets gelten für alle mit dem Zugangscode. Fehlt eine Vorlage später, wird sie beim Laden
gemeldet und übersprungen.

<p align="center">
  <img src="../bilder/spiele_sets.png" alt="Dialog Zeichen-Sets verwalten mit Umbenennen und Löschen je Set" width="800">
</p>

### Einstellungen

Knopf **„Einstellungen“**: Kartengröße und Seitenrand für Memory, Schrift der Namen,
**„Schriften prüfen…“** und **„Auf Standardeinstellungen setzen“** (nach einer Rückfrage
stehen alle Spiel-Einstellungen wieder auf den Standardwerten). Feldgröße, Joker, Spielerkarten
und Quiz-Spalten stellst du direkt im Spiel ein.

<p align="center">
  <img src="../bilder/spiele_einstellungen.png" alt="Einstellungen der Spiele mit dem Knopf Auf Standardeinstellungen setzen" width="800">
</p>

## Online-Bingo

### Für die Spielleitung

1. Bingo wählen, Zeichen auswählen, optional eine **Bezeichnung** eintragen (z. B.
   „Ausbildungsabend 12.01.“) und **„Online spielen…“** klicken. Es öffnet sich die Seite
   der Spielleitung. Diese Adresse ist dein **Leitungs-Link**: als Lesezeichen speichern.
   Die Bezeichnung lässt sich oben auf der Leitungsseite jederzeit ändern.
2. **Modus** wählen:
   - **Vor Ort:** gezogene Zeichen sieht nur die Spielleitung, z. B. am Beamer.
   - **Verteilt:** gezogene Zeichen erscheinen auch auf allen Handys.
3. Den **Teilnahme-Link** weitergeben („Link kopieren“) oder den **QR-Code** zeigen.

<p align="center">
  <img src="../bilder/bingo_leitung_warten.png" alt="Leitungsseite mit QR-Code, Teilnehmern und Start der ersten Runde" width="800">
</p>
4. Sind alle da: Feldgröße, Joker und Zeichen festlegen und
   **„Alle sind da – Runde starten“**. Erst jetzt bekommt jeder seine Karte.
5. **„Zeichen ziehen“** zieht das nächste Zeichen. **„Groß anzeigen“** zeigt es
   bildschirmfüllend für den Beamer. Über **„Karte“** in der Teilnehmerliste siehst du die
   Karte jedes Teilnehmers mit seinen Markierungen: gezogen, markiert, übersehen und falsch
   markiert.

<p align="center">
  <img src="../bilder/bingo_leitung_runde.png" alt="Leitungsseite während der Runde: Teilnehmer mit Knopf Karte und Stand der Markierungen" width="800">
</p>
<p align="center">
  <img src="../bilder/bingo_karte.png" alt="Karte eines Teilnehmers mit gezogenen, markierten, übersehenen und falsch markierten Feldern" width="700">
</p>
6. Meldet jemand **Bingo**, erscheint ein Fenster mit Signalton und seiner Karte; die
   Gewinnreihe ist hervorgehoben. Dann „Weiterspielen“ oder „Runde beenden“.
7. Unter demselben Link sind **beliebig viele Runden** möglich.
8. **„Spielsitzung beenden“** löscht alle Teilnehmer, Karten und Runden; der Link wird ungültig.
   Ohne Aktivität wird eine Spielsitzung nach 7 Tagen automatisch gelöscht.

**Übersicht der Spielsitzungen:** Bei Bingo zeigt **„Sitzungen…“** alle Spielsitzungen mit
Bezeichnung, Modus, Teilnehmern, Runden, letzter Aktivität und dem Datum des automatischen
Löschens. Hier lässt sich jede Spielsitzung gezielt **löschen** oder mit **„Öffnen“** als
Leitung in einem neuen Tab öffnen, auch auf einem anderen Gerät als dem, auf dem sie angelegt
wurde. Fehlt „Öffnen“, stammt die Spielsitzung aus einer älteren Version: Einmal über den
ursprünglichen Leitungs-Link geöffnet, geht es danach auch hier. Die Übersicht braucht den
Zugangscode; wer ihn hat, sieht, öffnet und löscht alle Spielsitzungen.

<p align="center">
  <img src="../bilder/bingo_sitzungen.png" alt="Übersicht der Spielsitzungen mit Öffnen und Löschen" width="800">
</p>

Wechselt ein Teilnehmer das Gerät, fragt die Leitungsseite nach: **„Erlauben“** oder
**„Ablehnen“**.

Gültig ist ein Bingo, wenn eine Reihe, Spalte oder Diagonale vollständig markiert ist und alle
markierten Zeichen darin gezogen wurden.

### Für Teilnehmer

<p align="center">
  <img src="../bilder/bingo_teilnehmer.png" alt="Bingo-Karte eines Teilnehmers am Handy" width="300">
</p>

1. Teilnahme-Link öffnen oder QR-Code scannen. Ein Konto oder Zugangscode ist nicht nötig.
2. Einen **Namen** eingeben und **„Beitreten“**. Der Name gilt nur für dieses Spiel.
3. Warten, bis die Spielleitung die Runde startet. Dann erscheint deine Karte.
4. Gezogene Zeichen auf der Karte antippen. Du kannst höchstens so viele Felder markieren, wie
   Zeichen gezogen wurden.
5. Ist eine Reihe, Spalte oder Diagonale voll: **„Bingo!“** tippen. Die Spielleitung prüft.

Wer während einer laufenden Runde beitritt, spielt ab der nächsten Runde mit.
