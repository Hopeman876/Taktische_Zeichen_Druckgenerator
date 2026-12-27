# Handbuch

Stand: Version 2.1.0

Den Taktische Zeichen Druckgenerator gibt es in drei Formen. Alle drei nutzen denselben
Rendering-Kern, die Ergebnisse (PDF, PNG, Spielbögen) sehen also überall gleich aus.

<p align="center">
  <img src="../bilder/beispiele_s2.png" alt="Beispiele: beschriftete Einzelschilder" width="900">
</p>

| App | Für wen | Läuft wo | Kapitel |
|---|---|---|---|
| **PC-App** | Alle, die Zeichen beschriften und drucken | Windows 10/11, portabel ohne Installation | [PC-App](pc-app.md) |
| **Web-App** (Druckgenerator im Browser) | Mehrere Nutzer, ohne Installation am PC, auch am Telefon | Docker-Container, z. B. auf der NAS | [Web-App](web-app.md) |
| **Spiele-App** (Spiele-Server) | Ausbilder: Memory, Schiffe versenken und Bingo drucken, Online-Bingo, Online-Schiffe-versenken und Online-Memory am Handy | eigener Docker-Container, unabhängig von den anderen | [Spiele-App](spiele-app.md) |

Für alle drei gilt:

- [Vorlagen, Schriften und Druckqualität](vorlagen-und-druck.md) – woher die Zeichen kommen,
  welche Schriften sie brauchen, Mindestauflösung **300 DPI** und richtig drucken.

Für Administratoren der beiden Container:

- [Betrieb mit Docker](betrieb.md) – Einrichtung auf der NAS, alle Einstellungen, Reverse-Proxy,
  Updates, Datensicherung und Fehlersuche.

## Welche App brauche ich?

- **Nur ich, an einem Windows-PC:** die [PC-App](pc-app.md). Sie braucht keinen Server und läuft
  auch vom USB-Stick.
- **Mehrere Personen, ohne Installation, auch am Telefon:** die [Web-App](web-app.md) auf einer
  NAS oder einem Server. Wahlweise mit Online-Bingo.
- **Nur Spiele für die Ausbildung, mit eigenem kleinen Vorlagenordner:** die
  [Spiele-App](spiele-app.md). Sie läuft **eigenständig**, ohne PC-App und ohne Web-App.

Die beiden Container sind unabhängig voneinander. Man kann einen oder beide betreiben; jeder hat
eigene Vorlagen, eigene Daten und einen eigenen Zugangscode.

## Weitere Dokumente

- [README](../../README.md) – Projektseite mit Bildern und Download
- [ENTWICKLUNG.md](../../ENTWICKLUNG.md) – für Entwickler: Bauen, CLI `tzdg`, Release
- [ARCHITEKTUR.md](../ARCHITEKTUR.md) – technischer Aufbau und Layout-Regeln
