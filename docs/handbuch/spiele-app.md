# Spiele-App (Spiele-Server)

Zurück zur [Übersicht](README.md). Einrichtung des Containers: [Betrieb mit Docker](betrieb.md).

Die Spiele-App läuft **eigenständig**: eigener Container, eigener kleiner Vorlagenordner, eigener
Zugangscode. PC-App oder Web-App werden dafür nicht gebraucht. Sie bietet **Memory**, **Schiffe versenken** und
**Bingo** als Druckbögen, dazu **Online-Bingo**, **Online-Schiffe-versenken** und **Online-Memory** am Handy.

> Die Bilder in diesem Kapitel zeigen schlichte Beispielzeichen, keine echten taktischen Zeichen.

Wer was braucht:

| Rolle | braucht | Kapitel |
|---|---|---|
| Ausbilder / Spielleitung | Adresse und Zugangscode | [Spiele drucken](#spiele-drucken), [Online-Bingo](#online-bingo), [Online-Schiffe-versenken](#online-schiffe-versenken), [Online-Memory](#online-memory) |
| Teilnehmer beim Online-Bingo | nur den Teilnahme-Link oder QR-Code | [Für Teilnehmer](#für-teilnehmer) |
| Teams bei Schiffe versenken | nur den Teilnahme-Link oder QR-Code | [Für die Teams](#für-die-teams) |
| Mitspieler beim Online-Memory | nur den Teilnahme-Link oder QR-Code | [Für die Mitspieler](#für-die-mitspieler) |

## Anmelden

Adresse aufrufen (im LAN z. B. `http://<NAS-IP>:18947`), Zugangscode eingeben. Danach öffnet
sich die Startseite und fragt: **„Was möchtest du machen?“**

<p align="center">
  <img src="../bilder/spiele_startseite.png" alt="Startseite der Spiele-App mit Kacheln zum Drucken und zum Online-Spielen" width="900">
</p>

- **Bingo**, **Memory** und **Schiffe versenken** öffnen die Spieleseite zum Drucken.
- **Online-Bingo**, **Online-Memory** und **Schiffe versenken online** öffnen sie für ein Spiel am Handy: Zeichen
  wählen, dann unten auf **„Online spielen…“** klicken.
- **Spielsitzungen** zeigt alle Online-Spiele zum Öffnen und Löschen.

Der Knopf **„Startseite“** oben links führt jederzeit zurück, deine Auswahl bleibt dabei erhalten.

Kurze **Touren** erklären die Seite. Sie starten von selbst, wenn du etwas zum ersten Mal öffnest:

- **Startseite** nach dem ersten Anmelden
- **Spiele drucken** (Spiel, Auswahl, Zeichen-Sets, Vorschau, Drucken)
- **Online-Bingo**, **Online-Memory** und **Schiffe versenken online** über die jeweilige Kachel

Über das **?** startest du jede Tour einzeln noch einmal. Mit „Tour beenden“ oder Escape
brichst du sie ab; sie startet dann nicht noch einmal von selbst. Gesehene Touren merkt sich jeder
Browser selbst.

Ist noch nichts ausgewählt, füllt die Tour die Auswahl vorübergehend mit Beispielzeichen aus dem
Vorlagenordner (bei leerem Ordner mit einfachen geometrischen Formen). Danach ist sie wieder leer.

<p align="center">
  <img src="../bilder/spiele_tour.png" alt="Tour der Spiele-App beim Schritt Zeichen-Sets" width="800">
</p>

## Spiele drucken

<p align="center">
  <img src="../bilder/spiele_auswahl.png" alt="Spiele-App: Zeichen auswählen, Druckoptionen, Namen korrigieren, Vorschau der Druckbögen" width="900">
</p>

1. **Spiel wählen:** auf der Startseite Bingo, Memory oder Schiffe versenken anklicken. Zum Wechseln
   gehst du über **„Startseite“** zurück; deine Auswahl bleibt erhalten.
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
| **Schiffe versenken** | A4 quer, Raster mit Spalten A, B, C … und Zeilennummern; je Seite ein Spielblatt und eine Lösungsseite | 32 Zeichen, 8 Spalten |
| **Bingo** | Spielerkarten mit Grafiken, Ziehkarten mit Namen, Kontrollliste für die Spielleitung | 5 × 5 mit Joker, 10 Spielerkarten |

**Bingo nachdrucken:** Gleicher **Startwert** und gleiche Auswahl ergeben dieselben Karten.
„Neu würfeln“ lost andere Karten aus.

### Zeichen-Sets

Eine Auswahl lässt sich mit **„Als Set speichern…“** unter einem Namen ablegen (z. B.
„Grundausbildung“) und später über **„Set laden“** wieder holen. Sind schon Zeichen gewählt, fragt die
App, ob das Set sie **ersetzen** oder **ergänzen** soll. Sets gelten für alle mit dem Zugangscode. Fehlt eine
Vorlage später, wird sie beim Laden gemeldet und übersprungen. Ein Set fasst höchstens 500 Zeichen.

**„Sets verwalten…“** zeigt alle gespeicherten Sets, ohne dass du sie vorher laden musst:

- **Exportieren** speichert ein Set als Datei (`*.tzdg-set.json`) für eine andere App. Sind
  [Memory-Bilder](#bilder-statt-namen) hinterlegt, entscheidest du per Häkchen, ob sie in der Datei stecken.
  Damit gibst du sie auch weiter.
- **Importieren…** nimmt Set-Dateien und **Projekte** des Druckgenerators (`*.tzdg.json`) an, auch mehrere auf
  einmal. Aus einem Projekt werden nur die Zeichen übernommen, jedes einmal und ohne Blanko-Schilder. Ist der
  Name vergeben, fragt die App nach. Vorhandene Memory-Bilder bleiben, wenn du nichts anderes wählst.
- **Umbenennen** und **Löschen**.

Die Dateien enthalten nicht die Grafiken der Zeichen. Die App sucht sie im eigenen Vorlagenordner, erst über
Kategorie und Name, dann nur über den Namen, wenn er eindeutig ist. Am besten sind die Vorlagenordner deiner
Apps gleich aufgebaut.

<p align="center">
  <img src="../bilder/spiele_sets.png" alt="Dialog Zeichen-Sets verwalten mit Export, Umbenennen und Löschen je Set" width="800">
</p>

### Druckoptionen

Alles, was den Druck betrifft, stellst du direkt im jeweiligen Spiel oben ein:

- **Memory:** Kartengröße (20 bis 190 mm) und Seitenrand (5 bis 40 mm)
- **Schiffe versenken:** Spalten
- **Bingo:** Feldgröße, Joker, Spielerkarten und Startwert
- **alle Spiele:** Schrift der Namen (gilt gemeinsam für alle drei)

**„Standardwerte“** setzt die Werte des geöffneten Spiels und die Schrift nach einer Rückfrage zurück.
**„Schriften prüfen …“** findest du im **?-Menü**.

## Online-Bingo

### Für die Spielleitung

1. Auf der Startseite **Online-Bingo** wählen, Zeichen auswählen, optional eine **Bezeichnung** eintragen (z. B.
   „Ausbildungsabend 12.01.“) und **„Online spielen…“** klicken. Es öffnet sich die Seite
   der Spielleitung (bei vielen Zeichen steht dort kurz „Spiel wird vorbereitet …“). Diese Adresse ist dein **Leitungs-Link**: als Lesezeichen speichern.
   Die Bezeichnung lässt sich oben auf der Leitungsseite jederzeit ändern.
2. **Modus** wählen:
   - **Vor Ort:** gezogene Zeichen sieht nur die Spielleitung, z. B. am Beamer.
   - **Verteilt:** gezogene Zeichen erscheinen auch auf allen Handys.
3. Den **Teilnahme-Link** weitergeben („Link kopieren“) oder den **QR-Code** zeigen.
   Mit Beginn der ersten Runde klappt der QR-Code ein, damit mehr Platz für das Spiel ist. Kommt noch
   jemand dazu, holt **„QR-Code zeigen“** ihn zurück. Das Spiel steht dann oben, Link und
   Teilnehmer darunter (gilt für alle drei Online-Spiele).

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

**Übersicht der Spielsitzungen:** Bei allen Online-Spielen zeigt **„Sitzungen…“** die Spielsitzungen
aller drei Spiele mit Bezeichnung, Spiel und Modus, Teilnehmern, Runden, letzter Aktivität und dem Datum des automatischen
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

## Online-Schiffe-versenken

Zwei Teams spielen gegeneinander, die Spielleitung entscheidet. Beide Teams haben **dasselbe
Blatt** (Standard 8 × 4 = 32 Zeichen, wie beim gedruckten Spiel).

Die Touren **Online-Bingo** und **Schiffe versenken online** (über das **?**) erklären diese beiden Spiele in je
acht kurzen Schritten: Zeichen wählen, Einstellungen, Starten, Teilnehmer, Ablauf einer Runde,
Auswertung und Spielsitzungen. Die
Schritte zur Spielleitung (Teilnehmer, Runde, Bingo-Meldung, Spielfeld, Entscheidung, Historie)
öffnen dafür die echte Leitungsseite mit Beispieldaten und heben die jeweilige Stelle hervor
(oben steht „Beispielansicht der Spielleitung“). Dabei wird nichts gespeichert.

<p align="center">
  <img src="../bilder/schiffe_tour.png" alt="Tour beim Schritt Schiffe versenken: Ein Zug, mit der Beispielansicht der Spielleitung" width="600">
</p>

### Für die Spielleitung

1. **Schiffe versenken** wählen und Zeichen auswählen. Für mehrere Runden hintereinander nimmst
   du am besten **doppelt so viele Zeichen wie Felder** (Knopf „64 Zeichen für mehrere Runden“,
   danach z. B. „Zufällig auswählen“). Jede Runde bekommt neu gemischte Zeichen, zuerst die, die
   noch nicht dran waren.
2. Optional eine **Bezeichnung**, dazu **„Treffer zum Sieg“** (Standard 5) und **„Online
   spielen…“**. Es öffnet sich die Seite der Spielleitung (dein **Leitungs-Link**).

   <p align="center">
     <img src="../bilder/schiffe_online_leiste.png" alt="Leiste unten in der Spiele-App: Bezeichnung, Treffer zum Sieg, 64 Zeichen für mehrere Runden, Online spielen und Sitzungen" width="900">
   </p>

3. **Teilnahme-Link** oder **QR-Code** weitergeben (klappt ab der ersten Runde ein, **„QR-Code
   zeigen“** öffnet ihn wieder). Jeder tritt mit Namen einem Team bei. Die
   Teamnamen lassen sich ändern, mit ← / → setzt du jemanden ins andere Team, mit ✕ entfernst
   du jemanden.

   <p align="center">
     <img src="../bilder/schiffe_leitung_warten.png" alt="Leitungsseite mit QR-Code und den beiden Teams samt ihren Mitgliedern" width="800">
   </p>

4. Spalten, Zeilen und Treffer zum Sieg prüfen und **„Runde starten“**. Die erste Runde beginnt
   ein zufälliges Team, jede weitere der Verlierer der letzten Runde.
5. Das Team am Zug wählt ein Feld. Das Zeichen erscheint bei dir groß, **der Name ist
   eingeklappt** („Name anzeigen“, wird vor jedem neuen Zeichen wieder eingeklappt). Das andere
   Team sieht das Zeichen als Fenster am Handy, ohne Namen. Hinter der Lage steht, **wer im Team
   gewählt hat** (z. B. „von Carla“), damit es bei Diskussionen im Team klar ist.
6. Das befragte Team nennt den Namen. Du entscheidest: **„Richtig benannt – abgewehrt“** oder
   **„Nicht benannt – Treffer“**. Danach ist das andere Team dran.
7. Wer zuerst die Treffer zum Sieg hat, gewinnt die Runde. Sind alle Felder gewählt, gewinnt das
   Team mit mehr Treffern, sonst ist es unentschieden. Die gewonnenen Runden zählen mit.

<p align="center">
  <img src="../bilder/schiffe_leitung_runde.png" alt="Laufende Runde bei der Spielleitung: Punktestand, Spielblatt mit farbigen Feldern und das gewählte Zeichen mit Name einklappbar und den Knöpfen zum Entscheiden" width="900">
</p>

- **„Groß anzeigen“** ist die Beamer-Ansicht: Punktestand und Blatt, bei einem gewählten Feld
  das Zeichen groß (Name eingeklappt) mit den Knöpfen zum Entscheiden.

  <p align="center">
    <img src="../bilder/schiffe_beamer.png" alt="Beamer-Ansicht mit Punktestand und dem gewählten Zeichen, Name eingeklappt" width="800">
  </p>

- Hat ein Team kein Gerät, klickst du das Feld auf dem Blatt für das Team an, das am Zug ist.
- **„Auswahl zurücknehmen“** hilft, wenn sich ein Team verklickt hat. **„Letzte Entscheidung
  ändern“** kehrt die letzte Entscheidung um, auch wenn sie die Runde beendet hat.
- Unter dem Blatt steht die ausklappbare **Historie**: je Team eine Spalte mit Miniatur, Lage
  (z. B. „A4“), „Treffer“ oder „Abgewehrt“ und wer gewählt hat („von Anna“, bei stellvertretender
  Wahl „von Spielleitung“). Ein Klick auf die Miniatur zeigt das Zeichen groß,
  gut für die Nachbesprechung. Nach Rundenende sind keine Markierungen mehr möglich, die Historie
  bleibt bis zur nächsten Runde.
- Spielsitzungen erscheinen in derselben Übersicht **„Sitzungen…“** wie Online-Bingo und werden
  ebenfalls nach 7 Tagen ohne Aktivität gelöscht.

**So liest du das Blatt:** Ein entschiedenes Feld wird ganz in der Farbe des Teams gefüllt, das
den **Punkt** bekommt. Ein **Stern** ist ein Treffer (Punkt für das Team, das gewählt hat), ein
**Schild** ein abgewehrtes Zeichen (Punkt für das Team, das es richtig benannt hat). Die Zahl in
der Ecke ist die Teamnummer, auf breiten Bildschirmen stehen zusätzlich „Treffer“ oder
„Abgewehrt“ und der Teamname im Feld. Die Legende steht unter dem Blatt. Ein blinkendes Feld ist
gewählt, aber noch nicht entschieden. Fährst du mit der Maus über ein Feld, siehst du auch, wer
es gewählt hat.

### Für die Teams

1. Teilnahme-Link öffnen oder QR-Code scannen, **Namen** eingeben, **Team** wählen und
   **„Beitreten“**. Mehrere Geräte pro Team sind möglich.
2. Seid ihr am Zug, tippt ein Feld an, es gilt sofort. Wer aus dem Team zuerst tippt, wählt. Alle
   sehen, wer gewählt hat („Ihr habt C4 gewählt (von Carla)“), auch später in der Historie.
3. Hat das andere Team gewählt, erscheint das Zeichen ohne Namen: Nennt der Spielleitung den
   Namen. **„Ausblenden“** schließt das Fenster, wenn ihr das Blatt sehen wollt.
4. Die Namen der Zeichen stehen erst nach Rundenende in der Historie.

<p align="center">
  <img src="../bilder/schiffe_team_beitreten.png" alt="Beitreten am Handy mit Name und Teamwahl" width="240">
  <img src="../bilder/schiffe_team_frage.png" alt="Fenster am Handy: Wie heißt dieses Zeichen? mit dem gewählten Zeichen ohne Namen" width="240">
  <img src="../bilder/schiffe_team_historie.png" alt="Spielblatt am Handy mit farbigen Feldern, Legende und Historie mit wer gewählt hat" width="240">
</p>

## Online-Memory

Alle spielen auf **einem gemeinsamen Feld**. Zu jedem Paar gehören die Karte mit dem Zeichen und eine
zweite Karte mit dem Namen oder einem **hinterlegten Bild**, z. B. einem Foto des echten Fahrzeugs.

### Bilder statt Namen

1. Auf der Startseite **Online-Memory** wählen und Zeichen auswählen.
2. Neben dem Zeichen auf **„＋ Bild“** klicken und ein Bild wählen (am Handy geht auch die Kamera).
3. Das Bild ist sofort **dauerhaft gespeichert** und bei jedem weiteren Spiel wieder da.

<p align="center">
  <img src="../bilder/memory_auswahl.png" alt="Auswahl für Online-Memory: neben jedem Zeichen das hinterlegte Bild oder der Knopf zum Hinzufügen" width="900">
</p>

- Zeichen ohne Bild zeigen weiter den Namen, beides lässt sich mischen.
- Ein Klick auf das kleine Bild ersetzt oder entfernt es. **„Bilder verwalten…“** zeigt alle.
- Die Bilder gelten für alle, die den Zugangscode haben, und sind in der Datensicherung enthalten.
- Das Bild gehört zur Datei der Vorlage. Wird sie umbenannt oder verschoben, hinterlegst du es neu;
  das alte steht dann unter „Bilder verwalten…“ mit einem Hinweis.
- Gespeichert wird eine verkleinerte Kopie ohne Aufnahmeort und andere Zusatzdaten.
- Die gedruckten Memory-Karten zeigen weiterhin den Namen.

### Für die Spielleitung

1. Optional eine **Bezeichnung** eintragen, die Spielweise wählen und **„Online spielen…“** klicken.
   Es öffnet sich die Seite der Spielleitung (dein **Leitungs-Link**).
   - **Jeder für sich:** alle decken reihum auf, in der Reihenfolge des Beitretens.
   - **Zwei Teams:** die Teams wechseln sich ab, jeder im Team darf aufdecken.
2. **Teilnahme-Link** oder **QR-Code** weitergeben. Ab der ersten Runde klappt der QR-Code ein,
   **„QR-Code zeigen“** öffnet ihn wieder.
3. **Paare** (2 bis 32) und **„Karten offen“** festlegen: so viele Sekunden bleiben zwei nicht passende
   Karten sichtbar. **„Hinterlegte Bilder statt der Namen zeigen“** schaltest du je Runde an oder aus.
4. Runde starten. Wer beginnt, wird in der ersten Runde ausgelost.

- **„Groß anzeigen“** ist die Beamer-Ansicht.
- Die Kartengröße richtet sich nach Bildschirm und Anzahl der Paare, sodass immer alle Karten zu sehen sind.
  Bei vielen Paaren werden sie am Handy klein; die aufgedeckten Karten stehen zusätzlich groß über dem Feld.
- Hat jemand kein Gerät, sagt er die Nummer der Karte an und du klickst sie an.
- **„Überspringen“** gibt den Zug weiter, **„Jetzt verdecken“** wartet die Sekunden nicht ab.
- Unter demselben Link sind beliebig viele Runden möglich. Zeichen, die noch nicht dran waren, kommen zuerst.

<p align="center">
  <img src="../bilder/memory_beamer.png" alt="Beamer-Ansicht mit dem gemeinsamen Kartenfeld, der Partei am Zug und dem Punktestand" width="800">
</p>

### Vor Ort am Beamer oder großen Touchbildschirm

Dafür braucht niemand ein Handy:

1. Spielweise **„Zwei Teams“** wählen und starten. Es muss niemand beitreten, die Teamnamen änderst du auf der Leitungsseite.
2. **„Runde starten“** und **„Groß anzeigen“**. Für das volle Bild blendest du den Browser aus (am PC mit F11).
3. Am Touchbildschirm tippen die Teams die Karten selbst an. Am Beamer sagen sie die Nummer an und du klickst.
4. **„Nächste Runde“** startet mit denselben Einstellungen weiter, ohne die große Ansicht zu verlassen.

„Jeder für sich“ braucht die Namen der Mitspieler. Dafür tritt jeder einmal am Handy bei.

### Für die Mitspieler

<p align="center">
  <img src="../bilder/memory_mitspieler.png" alt="Memory am Handy: gefundenes Paar aus Zeichen und Bild, darunter das Kartenfeld" width="300">
</p>

1. Teilnahme-Link öffnen oder QR-Code scannen, **Namen** eingeben, bei zwei Teams das Team wählen und **„Beitreten“**.
2. Bist du dran, tippst du zwei Karten an. Passen sie zusammen, zählt das Paar für dich und du bist noch einmal dran.
3. Passen sie nicht, merken sich alle die Karten. Danach ist der Nächste dran.
4. Wer am Ende die meisten Paare hat, gewinnt.

Wer während einer laufenden Runde beitritt, spielt bei „Jeder für sich“ ab der nächsten Runde mit.
