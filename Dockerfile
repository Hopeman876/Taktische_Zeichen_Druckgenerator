# Zwei Images aus einem Dockerfile (Oberflaeche und Rust werden nur einmal gebaut):
#   web     Druckgenerator im Browser (Server tz-web)          – Standard (letztes Ziel)
#   spiele  Spiele-Server mit Online-Bingo (Server tz-spiele)
# Die Desktop-App (Tauri) wird hier nicht gebaut.
#
#   docker build --target web    -t taktische-zeichen-druckgenerator-web:local .
#   docker build --target spiele -t taktische-zeichen-spiele:local .
#
# Stufen: Oberflaeche bauen (Node) -> Server bauen + Lizenzlisten (Rust) -> gemeinsame Laufzeit
# -> je Server ein Ziel.

ARG NODE_VERSION=26
ARG RUST_VERSION=1
ARG DEBIAN_VERSION=trixie

# --- 1. Oberflaeche ------------------------------------------------------------------------------
FROM node:${NODE_VERSION}-${DEBIAN_VERSION}-slim AS oberflaeche
ENV NPM_CONFIG_UPDATE_NOTIFIER=false NPM_CONFIG_FUND=false NPM_CONFIG_AUDIT=false
WORKDIR /src/app
COPY app/package.json app/package-lock.json ./
RUN npm ci
COPY app/ ./
# GPL-Text fuer den "Ueber"-Dialog
COPY LICENSE /src/LICENSE
RUN npm run build

# --- 2. Server -----------------------------------------------------------------------------------
FROM rust:${RUST_VERSION}-${DEBIAN_VERSION} AS server
WORKDIR /src
COPY . .
# Angezeigte Version (crates/tz-core/build.rs): APP_VERSION nur beim Release, sonst Cargo.toml + GIT_SHA.
ARG APP_VERSION=
ARG GIT_SHA=
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p tz-web -p tz-spiele \
    && cp target/release/tz-web target/release/tz-spiele /
# Lizenztexte aller Fremdkomponenten des Servers und der Oberflaeche (wie bei der Desktop-App)
COPY --from=oberflaeche /usr/local/bin/node /usr/local/bin/node
COPY --from=oberflaeche /src/app/node_modules app/node_modules
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    ZIEL="$(rustc -vV | sed -n 's/^host: //p')" \
    && node app/scripts/lizenzen.mjs --paket tz-web --plattform "$ZIEL" --ziel /lizenzen-web.txt \
    && node app/scripts/lizenzen.mjs --paket tz-spiele --plattform "$ZIEL" --ziel /lizenzen-spiele.txt

# --- 3. Gemeinsame Laufzeit ----------------------------------------------------------------------
FROM debian:${DEBIAN_VERSION}-slim AS laufzeit

# Wechselt alle zwei Wochen (Workflow): erzwingt frische Sicherheitsupdates der Basis.
ARG APT_STAND=0
# Schriften: DejaVu als Rueckfall, Liberation ersetzt Arial/Times/Courier metrisch passend.
RUN echo "Update-Stand ${APT_STAND}" \
    && apt-get update \
    && apt-get upgrade -y \
    && apt-get install -y --no-install-recommends tini tzdata fonts-dejavu-core fonts-liberation \
    && rm -rf /var/lib/apt/lists/*
# setuid/setgid-Bits entfernen: im Container braucht niemand Rechte-Erhoehung.
RUN find / -xdev -perm /6000 -type f -exec chmod a-s {} +

# Fester Dienstnutzer (UID/GID 1000); in Compose per PUID/PGID ueberschreibbar.
RUN groupadd --gid 1000 app && useradd --uid 1000 --gid 1000 --no-create-home --shell /usr/sbin/nologin app

WORKDIR /app
COPY --from=oberflaeche /src/app/dist /app/static
COPY LICENSE /app/LICENSE
COPY LICENSE /app/static/LICENSE.txt
# Nur die Schreibordner gehoeren dem Dienst; der Code bleibt root (unveraenderlich fuer die App).
RUN mkdir -p /app/data /app/vorlagen /app/schriften && chown app:app /app/data

# Leer = "unbekannt" (erste Logzeile und /api/health). Die Version steckt im Programm (Stufe 2).
ARG BUILD_DATE=
ENV BUILD_DATE=${BUILD_DATE} \
    PORT=8080 \
    DATA_DIR=/app/data \
    VORLAGEN_DIR=/app/vorlagen \
    SCHRIFTEN_DIR=/app/schriften \
    STATIC_DIR=/app/static \
    TZ=Europe/Berlin

EXPOSE 8080
ENTRYPOINT ["/usr/bin/tini", "--"]

# --- 4a. Spiele-Server ---------------------------------------------------------------------------
FROM laufzeit AS spiele
COPY --from=server /tz-spiele /app/tz-spiele
COPY --from=server /lizenzen-spiele.txt /app/static/LIZENZEN-DRITTANBIETER.txt
# Build-Probe: SQLite, Schriften, Vektor-PDF und Zeitzone muessen im fertigen Image funktionieren.
RUN /app/tz-spiele selbsttest
USER app
HEALTHCHECK --interval=2m --timeout=5s --start-period=30s --retries=3 CMD ["/app/tz-spiele", "health"]
CMD ["/app/tz-spiele"]

# --- 4b. Druckgenerator (Standard-Ziel, daher zuletzt) -------------------------------------------
FROM laufzeit AS web
COPY --from=server /tz-web /app/tz-web
COPY --from=server /lizenzen-web.txt /app/static/LIZENZEN-DRITTANBIETER.txt
RUN /app/tz-web selbsttest
USER app
HEALTHCHECK --interval=2m --timeout=5s --start-period=30s --retries=3 CMD ["/app/tz-web", "health"]
CMD ["/app/tz-web"]
