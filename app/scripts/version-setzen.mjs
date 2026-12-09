// Setzt die Programmversion an allen Stellen, an denen sie steht:
// Cargo.toml (Quelle fuer Rust, PDF-Hinweis und "Ueber"-Dialog), package.json, package-lock.json,
// tauri.conf.json, die Kopfzeile von CLAUDE.md (Version und "Updated"-Datum) und das Versions-Abzeichen
// im Kopf von README.md. Cargo.lock zieht Cargo beim Bauen nach.
//
// Aufruf: node app/scripts/version-setzen.mjs 2.0.0   (Release-Workflow, auch lokal nutzbar)

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
/** Heutiges Datum (UTC) als JJJJ-MM-TT fuer die Kopfzeile von CLAUDE.md. */
const DATUM = new Date().toISOString().slice(0, 10);
const SEMVER = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/;
/** shields.io-Farben des Versions-Abzeichens in README.md. */
const FARBE_VERSION = "green";
const FARBE_VORABVERSION = "orange";

const version = process.argv[2];
if (!version || !SEMVER.test(version)) {
  console.error(`'${version ?? ""}' ist keine gueltige Version (z.B. 2.0.0 oder 2.0.0-pre-release, ohne 'v')`);
  process.exit(1);
}

/** Ersetzt die erste Fundstelle von `muster` (Zeilenmodus); fehlt sie, bricht das Skript ab. */
function ersetze(datei, muster, neu) {
  const pfad = join(WURZEL, datei);
  const text = readFileSync(pfad, "utf8");
  if (!muster.test(text)) {
    console.error(`${datei}: Versionsangabe nicht gefunden`);
    process.exit(1);
  }
  writeFileSync(pfad, text.replace(muster, neu));
  console.log(`${datei}: ${version}`);
}

ersetze("Cargo.toml", /^version = ".*"$/m, `version = "${version}"`);
ersetze("app/package.json", /^(  "version": ")[^"]*(")/m, `$1${version}$2`);
ersetze("app/src-tauri/tauri.conf.json", /^(  "version": ")[^"]*(")/m, `$1${version}$2`);
ersetze("CLAUDE.md", /^(\*\*Version:\*\* v)\S+(.*\*\*Updated:\*\* )\d{4}-\d{2}-\d{2}/m, `$1${version}$2${DATUM}`);

// README: shields.io-Abzeichen; "-" ist dort Trennzeichen und wird verdoppelt.
// Vorabversionen (mit Bindestrich) orange, sonst gruen.
const abzeichenText = version.replace(/-/g, "--");
const abzeichenFarbe = version.includes("-") ? FARBE_VORABVERSION : FARBE_VERSION;
ersetze(
  "README.md",
  /badge\/Version-.*?-[a-z]+\.svg" alt="Version [^"]*"/,
  `badge/Version-${abzeichenText}-${abzeichenFarbe}.svg" alt="Version ${version}"`,
);

// package-lock.json fuehrt die Version zweimal (Wurzel und Paket "")
const lockPfad = join(WURZEL, "app/package-lock.json");
const lock = JSON.parse(readFileSync(lockPfad, "utf8"));
lock.version = version;
if (lock.packages?.[""]) lock.packages[""].version = version;
writeFileSync(lockPfad, JSON.stringify(lock, null, 2) + "\n");
console.log(`app/package-lock.json: ${version}`);
