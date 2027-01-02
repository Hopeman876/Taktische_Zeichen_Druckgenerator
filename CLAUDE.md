# Taktische Zeichen Druckgenerator - AI Guide

**Version:** v2.4.12 (Rust/Tauri rewrite) | **Updated:** 2026-12-24

## What Is This Project?

Desktop application (Windows first, portable) that prepares tactical signs (SVG/PNG templates)
with text overlays for printing: vector PDF (single signs with bleed, or A4 cutting sheets)
and PNG. The former Python/PyQt version (up to v0.8.x) lives in git history (last commit `5499f7a`).

**Tech Stack:** Rust (tz-core: usvg/resvg, svg2pdf, pdf-writer, rustybuzz) | Tauri 2 | Svelte 5 + TypeScript

## Structure

```
crates/tz-core/   Rendering core, no GUI, fully tested (start here for any print/layout logic)
                  Games (Memory/Quiz/Bingo): `spiel.rs`, `bingo.rs`; UI: `SpielDialog.svelte`, `lib/spiel.svelte.ts`
                  Sorting-case overview sheets: `uebersicht.rs`; UI `Uebersicht*.svelte`, `lib/uebersicht*.ts`
                  (document defaults in `Uebersicht::default()`); web projects/overviews in
                  `DATA_DIR/projekte` and `DATA_DIR/uebersichten` (tz-server `ablage.rs`, `projekte.rs`, `uebersichten.rs`)
                  Font check of a template folder: `schriftcheck.rs`; UI `SchriftenDialog.svelte`, CLI `tzdg schriften`
crates/tz-cli/    CLI `tzdg` (export from JSON job, preview, catalog)
crates/tz-befehle/ commands shared by desktop app and servers (preview, games, settings)
                  sign sets: rules + desktop file `sets.rs`; server storage tz-server `sets.rs`; exchange files `app/src/lib/setdatei.ts`
crates/tz-server/ shared server parts: config, access code + sessions, SQLite (migrations per server),
                  `/api/befehl` commands, downloads, security headers, `health`/`selbsttest`,
                  DB backup (`sicherung.rs`: `DATA_DIR/sicherung/`, restore from `DATA_DIR/wiederherstellen/`)
crates/tz-web/    Druckgenerator in the browser (Docker image `...-druckgenerator-web`, port 18946),
                  Online-Bingo / Online-Schiffe-versenken / Online-Memory optional via
                  `ONLINE_BINGO` / `ONLINE_SCHIFFE` / `ONLINE_MEMORY` (default on)
crates/tz-spiele/ standalone games server (image `taktische-zeichen-spiele`, port 18947): games as PDF,
                  Online-Bingo always (code in tz-server `bingo.rs`, `db_bingo.rs`);
                  only an allowlist of `/api/befehl` commands; UI `app/spiele.html` -> `src/spiele/`,
                  Bingo pages `app/src/bingo/` (route `/bingo#l=`/`#t=`, no access code);
                  Online-Schiffe-versenken (`schiffe.rs`, `db_schiffe.rs`, pages `app/src/schiffe/`, route `/schiffe`)
                  shares sessions/participants/overview with Bingo (`spielart` column);
                  Online-Memory (`partie.rs` rules, `memory.rs`, `db_memory.rs`, pages `app/src/memory/`, route `/memory`)
                  too; permanent pictures per sign in `paarbilder.rs` / `lib/paarbilder.svelte.ts`
app/src/          UI (Svelte 5 runes): lib/store.svelte.ts (state), lib/api.ts, lib/types.ts
                  runs in Tauri AND in the browser: lib/api.ts switches invoke/fetch (`istWeb`,
                  `istSpieleServer`), lib/plattform.ts wraps file dialogs vs. download/upload;
                  start pages `Startseite.svelte` / `spiele/SpieleStartseite.svelte` (`store.startseite`), one tour per area
                  (`lib/tour.ts`, `lib/touren.svelte.ts`); UI says "Projekt" for the code's Auftrag/Session;
                  phone layout < 760px; two Vite entries: index.html and spiele.html
app/src-tauri/    Thin Tauri command layer over tz-core (settings, dialogs, threads, progress)
docs/             ARCHITEKTUR.md (architecture, layout rules), ROADMAP.md (open items), bilder/ (README images)
                  releases/v<version>.md (change notes, German, read by the release workflow)
README.md         user-facing project page (German, with screenshots) - keep technical details in ENTWICKLUNG.md
ENTWICKLUNG.md    developer docs: build, CLI, release via "Run workflow", licenses, portable files
.github/workflows/build.yml   tests, clippy, frontend check; Windows build + release only via workflow_dispatch (input version)
.github/workflows/docker-publish.yml   both images to GHCR (push development/claude/**, release via build.yml, weekly rebuild of latest release + development)
Dockerfile        one file, targets `web` (default) and `spiele`; deploy/<druckgenerator|spiele>/ compose + .env.example
docs/handbuch/    user + operator manual (German): README (overview), pc-app, web-app, spiele-app,
                  betrieb (Docker), vorlagen-und-druck (fonts, 300 DPI)
```

**Read `docs/ARCHITEKTUR.md` before changing layout or export code.**

## Critical Rules

1. **Single sources of truth**
   - Factory defaults ONLY in `DruckConfig::default()` (`crates/tz-core/src/config.rs`).
     New setting = field + default + check in `pruefe()` + input in `EinstellungenDialog.svelte`.
   - Mode labels/placeholders ONLY in `crates/tz-core/src/modus.rs` (UI gets them via `app_info`).
   - Serde names of modes must stay compatible with the Python version (`ov_staerke`, `ohne_text`, ...).
2. **Keep the pipeline vector.** Templates and overlay are separate layers; never rasterize for PDF.
3. **Quality gates (must pass before commit):**
   `cargo fmt --all --check`, `cargo clippy -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele --all-targets -- -D warnings`,
   `cargo test -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele`, and in `app/`: `npm run check`.
   New Tauri command = also add it to `crates/tz-server/src/befehle.rs` (same name and args; exception: sets,
   servers use `/api/spiele/sets`);
   the games server only offers commands listed in `crates/tz-spiele/src/main.rs` (BEFEHLE).
4. **Code style:** German domain terms and doc comments (as in existing code), English Rust/TS idioms.
   No magic numbers: named `const` in the module. No `unwrap()` on user data; return `tz_core::Error`.
   Typed TS (no `any`); UI texts may contain umlauts.
5. **Git:** NO automatic commits - only commit/push when the user explicitly asks.
   Commit messages: `<Typ>: <Kurzbeschreibung>` (Feature/Fix/Refactor/Docs/Test/Chore), imperative.
   Work on the `claude/*` branch named in the task; push with `git push -u origin <branch>`,
   retry up to 4 times with exponential backoff on network errors.
6. **Branch flow:** `claude/*` / feature branches → PR into `development` (squash merge; never directly into `main`).
   `main` = released state: only a PR `development` → `main` (merge commit, no squash) before a release;
   releases run from `main`; afterwards merge `main` back into `development`. Details: ENTWICKLUNG.md.

## Quick Commands

```bash
cargo test -p tz-core -p tz-cli -p tz-befehle -p tz-server -p tz-web -p tz-spiele   # no GUI deps needed
ZUGANG_CODE=testcode123 COOKIE_SECURE=false STATIC_DIR=app/dist VORLAGEN_DIR=<dir> DATA_DIR=<dir> cargo run -p tz-web
ZUGANG_CODE=spielcode123 COOKIE_SECURE=false PORT=18947 STATIC_DIR=app/dist VORLAGEN_DIR=<dir> DATA_DIR=<dir> cargo run -p tz-spiele
cargo run -p tz-cli -- export job.json    # headless export
cd app && npm install && npx tauri dev    # run the app (Linux needs libwebkit2gtk-4.1-dev)
cd app && npx tauri build                 # release build (Windows: NSIS installer + exe)
```

## Text Modes (internal id -> label)

`ov_staerke` OV + Stärke · `ort_staerke` Ort + Stärke · `schreiblinie_staerke` Schreiblinie + Stärke ·
`freitext` Schreiblinie oder Freitext (default) · `ruf` Ruf · `dateiname` Dateiname · `ohne_text` Nur Grafik.
Layouts: S2 (single sign) and S1 (double sign with writing lines on the right).
