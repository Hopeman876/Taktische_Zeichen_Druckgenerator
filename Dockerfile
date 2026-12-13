# Web-Version des Taktische Zeichen Druckgenerators (Server tz-web + Oberflaeche).
# Die Desktop-App (Tauri) wird hier nicht gebaut.
#
#   docker build -t taktische-zeichen-druckgenerator-web:local .
#
# Stufen: Oberflaeche bauen (Node) -> Server bauen + Lizenzliste (Rust) -> schlankes Laufzeit-Image.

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
RUN npm run build

# --- 2. Server -----------------------------------------------------------------------------------
FROM rust:${RUST_VERSION}-${DEBIAN_VERSION} AS server
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p tz-web \
    && cp target/release/tz-web /tz-web
# Lizenztexte aller Fremdkomponenten des Servers und der Oberflaeche (wie bei der Desktop-App)
COPY --from=oberflaeche /usr/local/bin/node /usr/local/bin/node
COPY --from=oberflaeche /src/app/node_modules app/node_modules
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    node app/scripts/lizenzen.mjs --paket tz-web --plattform "$(rustc -vV | sed -n 's/^host: //p')" \
        --ziel /LIZENZEN-DRITTANBIETER.txt

# --- 3. Laufzeit ---------------------------------------------------------------------------------
FROM debian:${DEBIAN_VERSION}-slim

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
COPY --from=server /tz-web /app/tz-web
COPY --from=oberflaeche /src/app/dist /app/static
COPY --from=server /LIZENZEN-DRITTANBIETER.txt /app/static/LIZENZEN-DRITTANBIETER.txt
COPY LICENSE /app/LICENSE
# Nur die Schreibordner gehoeren dem Dienst; der Code bleibt root (unveraenderlich fuer die App).
RUN mkdir -p /app/data /app/vorlagen /app/schriften && chown app:app /app/data

# Leer = Version aus Cargo.toml bzw. "unbekannt" (erste Logzeile und /api/health).
ARG APP_VERSION=
ARG GIT_SHA=
ARG BUILD_DATE=
ENV APP_VERSION=${APP_VERSION} \
    GIT_SHA=${GIT_SHA} \
    BUILD_DATE=${BUILD_DATE} \
    PORT=8080 \
    DATA_DIR=/app/data \
    VORLAGEN_DIR=/app/vorlagen \
    SCHRIFTEN_DIR=/app/schriften \
    STATIC_DIR=/app/static \
    TZ=Europe/Berlin

# Build-Probe: SQLite, Schriften, Vektor-PDF und Zeitzone muessen im fertigen Image funktionieren.
RUN /app/tz-web selbsttest

USER app
EXPOSE 8080
HEALTHCHECK --interval=2m --timeout=5s --start-period=30s --retries=3 CMD ["/app/tz-web", "health"]
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/app/tz-web"]
