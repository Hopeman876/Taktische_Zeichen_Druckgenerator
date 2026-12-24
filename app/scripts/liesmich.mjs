// Erzeugt die LIESMICH.md der portablen ZIP aus README.md: Verweise auf Dateien des Repositorys und
// Bilder werden zu GitHub-Adressen, weil es diese Dateien in der ZIP nicht gibt.
//
// Aufruf: node scripts/liesmich.mjs --stand v2.4.0 --ziel <datei>   (Tag oder Commit; Release-Workflow)

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const REPOSITORY = "https://github.com/Hopeman876/Taktische_Zeichen_Druckgenerator";
/** Verweise, die nicht umgeschrieben werden: vollstaendige Adressen und Sprungmarken. */
const BLEIBT = /^([a-z]+:|#)/i;

function option(name) {
  const i = process.argv.indexOf(`--${name}`);
  const wert = i >= 0 ? process.argv[i + 1] : undefined;
  if (!wert) {
    console.error(`--${name} fehlt`);
    process.exit(1);
  }
  return wert;
}

const stand = option("stand");
const ziel = resolve(option("ziel"));

function adresse(pfad, art) {
  if (BLEIBT.test(pfad)) return pfad;
  // README verlinkt GitHub-Seiten wie Issues relativ zur Dateiansicht
  if (pfad.startsWith("../../")) return `${REPOSITORY}/${pfad.slice("../../".length)}`;
  // Ordner zeigt GitHub nur unter "tree" an
  if (pfad.endsWith("/")) return `${REPOSITORY}/tree/${stand}/${pfad.slice(0, -1)}`;
  return `${REPOSITORY}/${art}/${stand}/${pfad}`;
}

const text = readFileSync(resolve(WURZEL, "README.md"), "utf8")
  .replace(/\]\(([^)\s]+)\)/g, (_, pfad) => `](${adresse(pfad, "blob")})`)
  .replace(/href="([^"]+)"/g, (_, pfad) => `href="${adresse(pfad, "blob")}"`)
  .replace(/src="([^"]+)"/g, (_, pfad) => `src="${adresse(pfad, "raw")}"`);
writeFileSync(ziel, text);
console.log(`${ziel}: Verweise auf ${stand}`);
