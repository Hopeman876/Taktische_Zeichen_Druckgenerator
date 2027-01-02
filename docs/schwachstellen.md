# Schwachstellen-Bewertung (Docker-Image)

Der Workflow `docker-publish.yml` prüft jedes Image mit Trivy auf **behebbare** Funde der
Stufen HIGH und CRITICAL. Ein roter Scan blockiert kein Release, muss aber bewertet werden.

Hier stehen Funde, die bewusst (noch) nicht behoben werden, mit Begründung und Datum.
Behebbare Funde in der Basis verschwinden meist mit dem nächsten wöchentlichen Neubau;
Funde in Rust- oder npm-Abhängigkeiten über ein Dependabot-Update.

Was die Server nicht brauchen (Perl, util-linux, PAM, OpenSSL, apt, Debians SQLite …), entfernt das
Dockerfile. Die fest eingebauten Rust-Bibliotheken samt eigenem SQLite sieht der Image-Scan nicht.

| Datum | Fund | Paket | Bewertung | Nächster Schritt |
|---|---|---|---|---|
| 2027-01-02 | 11 CVEs, 1 hoch (CVE-2026-146838, Zeichensatz-Umwandlung) | glibc (`libc6`, `libc-bin`) | Betroffen sind `iconv`, `regcomp`/`regexec`, `glob`, `catopen`, DNS-Hilfen und `ldd`; beide Server binden keine dieser Funktionen ein | Korrektur von Debian kommt mit dem wöchentlichen Neubau |
| 2027-01-02 | 7 CVEs, keine hoch | GCC (`libgcc-s1`, `gcc-14-base`) | Die Lücken liegen in libstdc++, das nicht mehr im Image ist; gemeldet wird das gemeinsame Quellpaket | wie oben |
| 2027-01-02 | CVE-2026-91094, hoch | `dpkg` | Betrifft das Entpacken von Quellpaketen; dpkg wird im Container nie aufgerufen und bleibt nur als Paketliste für Scanner | wie oben |
| 2027-01-02 | 2 CVEs, niedrig | `dash` | Die Server starten keine Shell; `/bin/sh` bleibt für den von Dockhand umgeschriebenen Healthcheck | wie oben |
