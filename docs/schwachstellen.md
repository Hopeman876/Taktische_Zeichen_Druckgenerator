# Schwachstellen-Bewertung (Docker-Image)

Der Workflow `docker-publish.yml` prüft jedes Image mit Trivy auf **behebbare** Funde der
Stufen HIGH und CRITICAL. Ein roter Scan blockiert kein Release, muss aber bewertet werden.

Hier stehen Funde, die bewusst (noch) nicht behoben werden, mit Begründung und Datum.
Behebbare Funde in der Basis verschwinden meist mit dem nächsten zweiwöchentlichen Neubau;
Funde in Rust- oder npm-Abhängigkeiten über ein Dependabot-Update.

| Datum | Fund | Paket | Bewertung | Nächster Schritt |
|---|---|---|---|---|
| – | (bisher keine) | | | |
