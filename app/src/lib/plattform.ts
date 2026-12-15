// Dateien je nach Plattform: In der Desktop-App ueber Datei-Dialoge und das Dateisystem, im Browser
// ueber Download (Speichern) und Datei-Auswahl (Oeffnen). Ordner waehlen gibt es nur am Desktop.

import { open, save } from "@tauri-apps/plugin-dialog";
import { api, downloadAdresse, istWeb } from "./api";

/** Filter fuer JSON-Dateien im Datei-Dialog der Desktop-App. */
export interface DateiFilter {
  name: string;
  extensions: string[];
}

/** Startet im Browser einen Download von `href`. */
function herunterladen(href: string, dateiname?: string): void {
  const a = document.createElement("a");
  a.href = href;
  if (dateiname) a.download = dateiname;
  document.body.appendChild(a);
  a.click();
  a.remove();
}

/**
 * Speichert `daten` als JSON. Desktop: Speichern-Dialog; Browser: Download.
 * Liefert den Pfad bzw. Dateinamen oder `null` bei Abbruch.
 */
export async function jsonSpeichernUnter(
  daten: unknown,
  vorschlag: string,
  filter: DateiFilter[],
): Promise<string | null> {
  if (istWeb) {
    const url = URL.createObjectURL(new Blob([JSON.stringify(daten, null, 2)], { type: "application/json" }));
    herunterladen(url, vorschlag);
    setTimeout(() => URL.revokeObjectURL(url), 0);
    return vorschlag;
  }
  const pfad = await save({ filters: filter, defaultPath: vorschlag });
  if (!pfad) return null;
  await api.jsonSpeichern(pfad, daten);
  return pfad;
}

/** Laesst eine JSON-Datei waehlen und liest sie. `null` bei Abbruch. */
export async function jsonOeffnen<T>(filter: DateiFilter[]): Promise<T | null> {
  if (!istWeb) {
    const pfad = await open({ filters: filter, multiple: false });
    return typeof pfad === "string" ? api.jsonLaden<T>(pfad) : null;
  }
  const eingabe = document.createElement("input");
  eingabe.type = "file";
  eingabe.accept = filter.flatMap((f) => f.extensions.map((e) => `.${e}`)).join(",");
  const datei = await new Promise<File | null>((fertig) => {
    eingabe.onchange = () => fertig(eingabe.files?.[0] ?? null);
    eingabe.oncancel = () => fertig(null);
    eingabe.click();
  });
  return datei ? (JSON.parse(await datei.text()) as T) : null;
}

/** Zeigt eine Exportdatei bzw. einen Export-Ordner: Desktop oeffnet sie, der Browser laedt sie herunter. */
export async function exportOeffnen(pfad: string): Promise<void> {
  if (istWeb) herunterladen(downloadAdresse(pfad));
  else await api.pfadOeffnen(pfad);
}

/** Ordner waehlen (nur Desktop; im Browser bestimmt der Server die Ordner). */
/** Text als Datei herunterladen (Browser). */
export function textHerunterladen(text: string, dateiname: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: "text/plain;charset=utf-8" }));
  herunterladen(url, dateiname);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export async function ordnerWaehlen(titel: string, start: string): Promise<string | null> {
  if (istWeb) return null;
  const o = await open({ directory: true, defaultPath: start, title: titel });
  return typeof o === "string" ? o : null;
}
