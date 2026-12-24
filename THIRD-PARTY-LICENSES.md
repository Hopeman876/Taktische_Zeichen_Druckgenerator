# Third-Party Licenses

Der Taktische Zeichen Druckgenerator (© 2025–2026 Ramon Hoffmann) steht unter der GPL-3.0-or-later
(siehe [LICENSE](LICENSE)).
Die wichtigsten verwendeten Open-Source-Komponenten:

| Komponente | Lizenz | Verwendung |
|------------|--------|------------|
| Tauri 2 (+ plugin-dialog, plugin-opener) | Apache-2.0 OR MIT | Desktop-Hülle |
| svg2pdf, pdf-writer (Typst-Projekt) | MIT OR Apache-2.0 | Vektor-PDF-Erzeugung |
| usvg, resvg, tiny-skia | Apache-2.0 OR MIT / BSD-3-Clause | SVG-Verarbeitung, Rendering |
| fontdb, rustybuzz | MIT | Schriften, Textmessung |
| ttf-parser | MIT OR Apache-2.0 | Schriften lesen |
| image, png | MIT OR Apache-2.0 | Rasterbilder |
| serde, serde_json, rayon, chrono, thiserror, base64 | MIT OR Apache-2.0 | Infrastruktur |
| axum, tower-http, tokio (nur Server) | MIT | Web-Server |
| rusqlite (MIT) mit SQLite (gemeinfrei) (nur Server) | MIT / Public Domain | Datenbank |
| qrcode (nur Server) | MIT OR Apache-2.0 | QR-Codes der Online-Spiele |
| Svelte 5 | MIT | Oberfläche |
| @tauri-apps/api, @tauri-apps/plugin-dialog | Apache-2.0 OR MIT | Oberfläche ↔ Backend |
| Microsoft WebView2 Loader (Windows, in der EXE enthalten) | BSD-3-Clause | Verbindung zu WebView2 |
| Microsoft Edge WebView2 (Windows, Systemkomponente, nicht enthalten) | Microsoft-Lizenz | Anzeige der Oberfläche |

Alle Lizenzen sind mit der GPL-3.0 vereinbar (geprüft: MIT, Apache-2.0, BSD-2/3-Clause, Zlib,
Unicode-3.0, MPL-2.0, Unlicense, CC0-1.0, BSL-1.0, 0BSD).

Die **vollständigen Lizenztexte** aller in der Anwendung enthaltenen Komponenten werden bei jedem
Build von `app/scripts/lizenzen.mjs` erzeugt (`LIZENZEN-DRITTANBIETER.txt`) und liegen dem Installer
sowie der portablen ZIP bei. Die Docker-Images liefern sie unter `/LIZENZEN-DRITTANBIETER.txt` aus. Die vollständige Liste aller (auch indirekten)
Rust-Abhängigkeiten liefert `cargo tree`, die der Oberfläche `npm ls --all` in `app/`.

## Schriften

Die **PC-App** liefert keine Schriften mit. Sie nutzt installierte Systemschriften bzw. den Ordner
`fonts/` neben der EXE, deren Lizenzen beim jeweiligen Anbieter liegen.

Die **Docker-Images** enthalten als Ersatzschriften die Debian-Pakete `fonts-dejavu-core`
(Bitstream-Vera-Lizenz, DejaVu-Änderungen gemeinfrei) und `fonts-liberation` (SIL Open Font License 1.1).

## Basis der Docker-Images

Die Images bauen auf Debian auf und enthalten dessen Pakete (u. a. `tini`, MIT). Die Lizenztexte
aller Pakete liegen im Image unter `/usr/share/doc/<Paket>/copyright`, der Quellcode ist über
[sources.debian.org](https://sources.debian.org/) erhältlich.
