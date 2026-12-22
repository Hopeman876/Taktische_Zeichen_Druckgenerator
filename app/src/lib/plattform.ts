// Dateien je nach Plattform: In der Desktop-App ueber Datei-Dialoge und das Dateisystem, im Browser
// ueber Download (Speichern) und Datei-Auswahl (Oeffnen). Ordner waehlen gibt es nur am Desktop.

import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";
import { api, downloadAdresse, istWeb } from "./api";

/** Filter fuer JSON-Dateien im Datei-Dialog der Desktop-App. */
export interface DateiFilter {
  name: string;
  extensions: string[];
}

/** Projektdateien (`*.tzdg.json`). */
export const PROJEKT_FILTER: DateiFilter[] = [{ name: "Druckgenerator-Projekt", extensions: ["tzdg.json", "json"] }];
export const UEBERSICHT_FILTER: DateiFilter[] = [
  { name: "Übersicht für Sortierkoffer", extensions: ["tzdg-uebersicht.json", "json"] },
];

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
  const [datei] = await dateienWaehlen(filter.flatMap((f) => f.extensions.map((e) => `.${e}`)).join(","), false);
  return datei ? (JSON.parse(await datei.text()) as T) : null;
}

/** Gelesene JSON-Datei; `daten` fehlt, wenn sie nicht lesbar war. */
export interface JsonDatei {
  name: string;
  daten?: unknown;
}

const dateiname = (pfad: string): string => pfad.split(/[\\/]/).pop() ?? pfad;

/** Liest Dateien aus dem Browser (Auswahl oder Hineinziehen). */
export function browserDateienLesen(dateien: File[]): Promise<JsonDatei[]> {
  return Promise.all(
    dateien.map(async (d) => {
      try {
        // Kennung (BOM) mancher Windows-Programme am Dateianfang entfernen
        return { name: d.name, daten: JSON.parse((await d.text()).replace(/^\uFEFF/, "")) as unknown };
      } catch {
        return { name: d.name };
      }
    }),
  );
}

/** Liest Dateien der PC-App ueber ihren Pfad. */
export function pfadeLesen(pfade: string[]): Promise<JsonDatei[]> {
  return Promise.all(
    pfade.map(async (p) => {
      try {
        return { name: dateiname(p), daten: await api.jsonLaden<unknown>(p) };
      } catch {
        return { name: dateiname(p) };
      }
    }),
  );
}

/** Laesst im Browser Dateien waehlen (leer bei Abbruch). */
export function dateienWaehlen(accept: string, mehrere: boolean): Promise<File[]> {
  const eingabe = document.createElement("input");
  eingabe.type = "file";
  eingabe.accept = accept;
  eingabe.multiple = mehrere;
  return new Promise((fertig) => {
    eingabe.onchange = () => fertig([...(eingabe.files ?? [])]);
    eingabe.oncancel = () => fertig([]);
    eingabe.click();
  });
}

/** Laesst eine oder mehrere JSON-Dateien waehlen und liest sie. */
export async function jsonDateienOeffnen(filter: DateiFilter[]): Promise<JsonDatei[]> {
  if (istWeb) return browserDateienLesen(await dateienWaehlen(".json,application/json", true));
  const pfade = await open({ filters: filter, multiple: true });
  return pfade ? pfadeLesen(pfade) : [];
}

/** Laesst eine einzelne JSON-Datei waehlen; `null` bei Abbruch. */
export async function jsonDateiOeffnen(filter: DateiFilter[]): Promise<JsonDatei | null> {
  if (istWeb) return (await browserDateienLesen(await dateienWaehlen(".json,application/json", false)))[0] ?? null;
  const pfad = await open({ filters: filter, multiple: false });
  return typeof pfad === "string" ? (await pfadeLesen([pfad]))[0] : null;
}

/** Meldet in der PC-App Dateien, die ins Fenster gezogen werden. Liefert die Abmeldung. */
export function aufDateiDrop(cb: (pfade: string[]) => void): () => void {
  if (istWeb) return () => {};
  const abmelden = getCurrentWebview().onDragDropEvent((e) => {
    if (e.payload.type === "drop") cb(e.payload.paths);
  });
  return () => void abmelden.then((f) => f());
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
