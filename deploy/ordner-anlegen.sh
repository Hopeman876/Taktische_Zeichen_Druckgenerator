# Ordner auf der NAS anlegen. Als root ausführen: Dockhand-Konsole mit Benutzer "root",
# oder per SSH auf der NAS nach "sudo -i". Pfade bei Bedarf anpassen.

# 1. Prüfen: Hier müssen die freigegebenen Ordner der NAS erscheinen (z. B. docker).
#    Steht dort nichts oder "No such file", sieht diese Konsole die NAS-Ordner nicht.
ls /volume1

# 2. Datenordner: gehören dem Dienstkonto der Container (1000:1000)
mkdir -p /volume1/docker/taktische-zeichen-druckgenerator-web/data /volume1/docker/taktische-zeichen-spiele/data
chown -R 1000:1000 /volume1/docker/taktische-zeichen-druckgenerator-web/data /volume1/docker/taktische-zeichen-spiele/data

# 3. Vorlagen (Druckgenerator, Spiele) und Schriften: werden nur gelesen
mkdir -p /volume1/daten/Taktische_Zeichen_Grafikvorlagen /volume1/daten/Taktische_Zeichen_Spiele_Vorlagen /volume1/daten/Taktische_Zeichen_Schriften
