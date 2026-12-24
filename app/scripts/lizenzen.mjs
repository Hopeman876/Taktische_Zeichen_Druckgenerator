// Erzeugt app/src-tauri/LIZENZEN-DRITTANBIETER.txt mit den Lizenztexten aller Komponenten,
// die in der Windows-Anwendung enthalten sind (Rust-Abhaengigkeiten der App + Laufzeit-Pakete
// der Oberflaeche), dazu die Rust-Standardbibliothek und (Windows) der WebView2-Loader.
// MIT/Apache/BSD verlangen, dass diese Texte mitgeliefert werden. Fehlt einem Paket die Lizenzdatei,
// muss der Text unter app/lizenztexte/ liegen (siehe ERSATZTEXTE), sonst bricht das Skript ab.
//
// Aufruf: node scripts/lizenzen.mjs   (laeuft automatisch vor jedem `tauri build`)
// Web-Server (Docker-Image): node scripts/lizenzen.mjs --paket tz-web --plattform x86_64-unknown-linux-gnu --ziel <datei>

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const APP = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/** Wert einer Option `--name wert` aus der Befehlszeile, sonst `standard`. */
function option(name, standard) {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 && process.argv[i + 1] ? process.argv[i + 1] : standard;
}

const ZIEL = resolve(option("ziel", join(APP, "src-tauri", "LIZENZEN-DRITTANBIETER.txt")));
const ZIEL_PLATTFORM = option("plattform", "x86_64-pc-windows-msvc");
const APP_PAKET = option("paket", "tz-app");
const EIGENE_PAKETE = new Set(["tz-app", "tz-core", "tz-cli", "tz-befehle", "tz-server", "tz-web", "tz-spiele"]);
const LIZENZ_DATEI = /^(licen[cs]e|copying|notice)/i;
const TRENNER = "=".repeat(78);
const TEXTE = join(APP, "lizenztexte");
/** Pakete ohne eigene Lizenzdatei -> Lizenztext des Projekts (bzw. der angegebenen Lizenz) in app/lizenztexte/. */
const ERSATZTEXTE = {
  "alloc-stdlib": "alloc-stdlib.txt",
  "is-reference": "rich-harris-mit.txt",
  "locate-character": "rich-harris-mit.txt",
  selectors: "MPL-2.0.txt",
  "webview2-com": "webview2-com.txt",
  "webview2-com-macros": "webview2-com.txt",
  "webview2-com-sys": "webview2-com.txt",
  "zune-core": "zune-image.txt",
  "zune-jpeg": "zune-image.txt",
};
/** Dieses Paket bindet den WebView2-Loader von Microsoft statisch ein (eigene Lizenz). */
const WEBVIEW2_PAKET = "webview2-com-sys";

/** Lizenzdateien eines Paketordners (LICENSE, LICENSE-MIT, COPYING, NOTICE ...). */
function lizenzDateien(ordner) {
  if (!existsSync(ordner)) return [];
  return readdirSync(ordner)
    .filter((f) => LIZENZ_DATEI.test(f))
    .sort()
    .map((f) => ({ name: f, text: readFileSync(join(ordner, f), "utf8").trim() }));
}

/** Eigene Lizenzdateien des Pakets, sonst der hinterlegte Ersatztext. */
function texteFuer(name, ordner) {
  const eigene = lizenzDateien(ordner);
  if (eigene.length || !ERSATZTEXTE[name]) return eigene;
  return [hinterlegt(ERSATZTEXTE[name])];
}

function hinterlegt(datei) {
  return { name: datei, text: readFileSync(join(TEXTE, datei), "utf8").trim() };
}

/** Lizenzhinweise der Rust-Standardbibliothek aus der Toolchain (HTML -> Text). */
function standardbibliothek() {
  const wurzel = execFileSync("rustc", ["--print", "sysroot"], { cwd: APP }).toString().trim();
  const html = readFileSync(join(wurzel, "share", "doc", "rust", "COPYRIGHT-library.html"), "utf8");
  const text = html
    .replace(/<head>[\s\S]*?<\/head>/, "")
    .replace(/<[^>]+>/g, "")
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)))
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&amp;/g, "&")
    .replace(/[ \t]+$/gm, "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
  return { name: "COPYRIGHT-library", text };
}

function abschnitt(titel, lizenz, quelle, dateien) {
  const kopf = [TRENNER, titel, `Lizenz: ${lizenz || "siehe unten"}`];
  if (quelle) kopf.push(`Quelle: ${quelle}`);
  kopf.push(TRENNER);
  const texte = dateien.map((d) => `--- ${d.name} ---\n${d.text}`).join("\n\n");
  return `${kopf.join("\n")}\n\n${texte}\n`;
}

// --- Rust: alle normalen (nicht Build-/Test-)Abhaengigkeiten der App fuer Windows ----------
const meta = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--filter-platform", ZIEL_PLATTFORM], {
    cwd: APP,
    maxBuffer: 256 * 1024 * 1024,
  }).toString(),
);
const pakete = new Map(meta.packages.map((p) => [p.id, p]));
const knoten = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
const start = meta.packages.find((p) => p.name === APP_PAKET);
const besucht = new Set();
const stapel = [start.id];
while (stapel.length) {
  const id = stapel.pop();
  if (besucht.has(id)) continue;
  besucht.add(id);
  for (const dep of knoten.get(id)?.deps ?? []) {
    if (dep.dep_kinds.some((k) => k.kind === null)) stapel.push(dep.pkg);
  }
}
const rust = [...besucht]
  .map((id) => pakete.get(id))
  .filter((p) => !EIGENE_PAKETE.has(p.name))
  .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));

// --- Oberflaeche: Laufzeit-Pakete (inkl. Svelte, das in das Bundle kompiliert wird) --------
const pkg = JSON.parse(readFileSync(join(APP, "package.json"), "utf8"));
const npmNamen = new Set([...Object.keys(pkg.dependencies ?? {}), "svelte"]);
const npm = [];
const offen = [...npmNamen];
while (offen.length) {
  const name = offen.pop();
  const ordner = join(APP, "node_modules", name);
  if (!existsSync(join(ordner, "package.json"))) continue;
  const p = JSON.parse(readFileSync(join(ordner, "package.json"), "utf8"));
  npm.push({ name, version: p.version, lizenz: p.license, quelle: p.repository?.url ?? p.homepage, ordner });
  // Svelte-Laufzeit bindet eigene Abhaengigkeiten ein -> mit aufnehmen
  if (name === "svelte") {
    for (const d of Object.keys(p.dependencies ?? {})) if (!npmNamen.has(d)) (npmNamen.add(d), offen.push(d));
  }
}
npm.sort((a, b) => a.name.localeCompare(b.name));

const ohneText = [
  ...rust.filter((p) => !texteFuer(p.name, dirname(p.manifest_path)).length),
  ...npm.filter((p) => !texteFuer(p.name, p.ordner).length),
].map((p) => p.name);
if (ohneText.length) {
  console.error(`Ohne Lizenztext: ${ohneText.join(", ")} - Text unter app/lizenztexte/ ablegen und in ERSATZTEXTE eintragen`);
  process.exit(1);
}

// --- Ausgabe --------------------------------------------------------------------------------
const teile = [
  "Taktische Zeichen Druckgenerator - Lizenzen der verwendeten Komponenten",
  "",
  "Das Programm selbst steht unter der GNU General Public License v3.0 (oder spaeter), siehe LICENSE bzw. LICENSE.txt.",
  "Im Folgenden die Lizenztexte aller enthaltenen Fremdkomponenten.",
  `Rust-Komponenten: ${rust.length}, Oberflaechen-Komponenten: ${npm.length}`,
  "",
];
teile.push(abschnitt("Rust-Standardbibliothek", "MIT OR Apache-2.0", "https://github.com/rust-lang/rust", [standardbibliothek()]));
for (const p of rust) {
  teile.push(abschnitt(`${p.name} ${p.version} (Rust)`, p.license, p.repository, texteFuer(p.name, dirname(p.manifest_path))));
  if (p.name === WEBVIEW2_PAKET) {
    teile.push(
      abschnitt("Microsoft WebView2 Loader", "BSD-3-Clause", "https://www.nuget.org/packages/Microsoft.Web.WebView2", [
        hinterlegt("webview2-loader.txt"),
      ]),
    );
  }
}
for (const p of npm) {
  teile.push(abschnitt(`${p.name} ${p.version} (JavaScript)`, p.lizenz, p.quelle, texteFuer(p.name, p.ordner)));
}
writeFileSync(ZIEL, teile.join("\n"));
console.log(`${ZIEL}: ${rust.length} Rust- und ${npm.length} JS-Komponenten`);
