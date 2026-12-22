// Rechenregeln der Uebersichtsblaetter ohne Oberflaeche: Zellen, Einsetzen, Verschieben,
// automatisches Fuellen und Lesen der Dateien. Alle Funktionen aendern nur, was sie bekommen.

import { fuelleLuecken } from "./api";
import type {
  BlattMasse,
  Darstellung,
  DruckConfig,
  Koffer,
  Layout,
  Posten,
  Session,
  Uebersicht,
  UebersichtInfo,
  UebersichtProjekt,
  UebersichtSession,
  UebersichtZeichen,
  VorlageInfo,
  VorlageRef,
  Zelle,
} from "./types";

/** Rechteck aus Zellen (Zeile und Spalte ab 0). */
export interface Bereich {
  zeile: number;
  spalte: number;
  zeilen: number;
  spalten: number;
}

export type Ort = [zeile: number, spalte: number];

/** Schluessel einer Zelle in der Auswahl. */
export const schluessel = (zeile: number, spalte: number): string => `${zeile},${spalte}`;

export const ortVon = (s: string): Ort => {
  const [z, sp] = s.split(",").map(Number);
  return [z, sp];
};

/** Spaltenbreite eines Zeichens: S1-Doppelschilder brauchen zwei Zellen. */
export const breiteVon = (layout: Layout): number => (layout === "s1" ? 2 : 1);

/** Darstellung eines Zeichens in seiner Zelle (wie `darstellung` in tz_core). */
export const darstellungVon = (k: Koffer, zelle: Zelle, layout: Layout): Darstellung =>
  zelle.darstellung ?? (layout === "s1" ? k.darstellung_s1 : k.darstellung);

/** Dateiname einer Grafik als Text unter dem Zeichen (wie der Modus „Dateiname“ in tz_core). */
export const dateinameText = (z: UebersichtZeichen): string => z.name.replaceAll("_", " ");

export function zellenVon(b: Bereich): string[] {
  const liste: string[] = [];
  for (let z = b.zeile; z < b.zeile + b.zeilen; z++)
    for (let s = b.spalte; s < b.spalte + b.spalten; s++) liste.push(schluessel(z, s));
  return liste;
}

export const ueberlappt = (a: Bereich, b: Bereich): boolean =>
  a.zeile < b.zeile + b.zeilen &&
  b.zeile < a.zeile + a.zeilen &&
  a.spalte < b.spalte + b.spalten &&
  b.spalte < a.spalte + a.spalten;

export const passtInsRaster = (b: Bereich, k: Koffer): boolean =>
  b.zeile >= 0 && b.spalte >= 0 && b.zeile + b.zeilen <= k.zeilen && b.spalte + b.spalten <= k.spalten;

export const zelleBei = (k: Koffer, zeile: number, spalte: number): Zelle | undefined =>
  k.zellen.find((z) => ueberlappt(z, { zeile, spalte, zeilen: 1, spalten: 1 }));

/** Kleinstes Rechteck um alle ausgewaehlten Zellen. */
export function umfassend(auswahl: Iterable<string>): Bereich | null {
  const orte = [...auswahl].map(ortVon);
  if (orte.length === 0) return null;
  const zeilen = orte.map((o) => o[0]);
  const spalten = orte.map((o) => o[1]);
  const zeile = Math.min(...zeilen);
  const spalte = Math.min(...spalten);
  return { zeile, spalte, zeilen: Math.max(...zeilen) - zeile + 1, spalten: Math.max(...spalten) - spalte + 1 };
}

/**
 * Naechstgelegene freie Stelle fuer `zelle`: kleinster Abstand in Zellen, bei Gleichstand erst
 * dieselbe Zeile, dann rechts vor links und unten vor oben.
 */
export function naechsteFreie(zelle: Zelle, belegt: Bereich[], k: Koffer): Ort | null {
  const wertung = (z: number, s: number): number[] => [
    Math.abs(z - zelle.zeile) + Math.abs(s - zelle.spalte),
    Math.abs(z - zelle.zeile),
    Number(s < zelle.spalte),
    Number(z < zelle.zeile),
  ];
  let beste: { ort: Ort; wert: number[] } | null = null;
  for (let z = 0; z < k.zeilen; z++) {
    for (let s = 0; s < k.spalten; s++) {
      const hier = { ...zelle, zeile: z, spalte: s };
      if (!passtInsRaster(hier, k) || belegt.some((b) => ueberlappt(b, hier))) continue;
      const wert = wertung(z, s);
      const i = beste ? wert.findIndex((w, n) => w !== beste!.wert[n]) : 0;
      if (!beste || (i >= 0 && wert[i] < beste.wert[i])) beste = { ort: [z, s], wert };
    }
  }
  return beste?.ort ?? null;
}

/** Was beim Einsetzen eines Zeichens an einer Stelle passiert. */
export interface Einsatz {
  bereich: Bereich;
  /** Zelle unter dem Ziel, deren Inhalt ersetzt wird. */
  ersetzt: Zelle | null;
  /** Weitere belegte Nachbarn, die im Weg liegen (nur S1). */
  nachbarn: Zelle[];
  /** Verbundene Zelle bleibt bestehen und bekommt nur das neue Zeichen. */
  inVerbund: boolean;
}

/**
 * Stelle fuer ein Zeichen, das auf Zelle (`zeile`, `spalte`) soll. Ein S1-Schild weicht auf die
 * freie Seite aus. `null` = passt nicht ins Raster.
 */
export function einsatz(k: Koffer, breite: number, zeile: number, spalte: number, breiteAlt: number): Einsatz | null {
  const ersetzt = zelleBei(k, zeile, spalte) ?? null;
  if (ersetzt && (ersetzt.zeilen > 1 || ersetzt.spalten > breiteAlt) && ersetzt.spalten >= breite)
    return { bereich: ersetzt, ersetzt, nachbarn: [], inVerbund: true };
  const moeglich = (breite > 1 ? [spalte, spalte - 1] : [spalte])
    .map((s): Bereich => ({ zeile, spalte: s, zeilen: 1, spalten: breite }))
    .filter((b) => passtInsRaster(b, k))
    .map((bereich): Einsatz => ({
      bereich,
      ersetzt,
      nachbarn: k.zellen.filter((z) => z !== ersetzt && ueberlappt(z, bereich)),
      inVerbund: false,
    }));
  return moeglich.find((e) => e.nachbarn.length === 0) ?? moeglich[0] ?? null;
}

/** Neue Plaetze fuer die verdraengten Nachbarn (`null` = keine freie Stelle mehr). */
export function ausweichPlaetze(k: Koffer, e: Einsatz): (Ort | null)[] {
  const belegt: Bereich[] = [e.bereich, ...k.zellen.filter((z) => z !== e.ersetzt && !e.nachbarn.includes(z))];
  return e.nachbarn.map((n) => {
    const ort = naechsteFreie(n, belegt, k);
    if (ort) belegt.push({ ...n, zeile: ort[0], spalte: ort[1] });
    return ort;
  });
}

/**
 * Verschiebt Zellen gemeinsam; belegte Ziele tauschen den Platz. `false` = passt nicht, dann
 * bleibt alles, wie es war.
 */
export function verschiebe(k: Koffer, gruppe: Zelle[], dz: number, ds: number): boolean {
  const vorher = gruppe.map((z) => ({ ...z }));
  const ziele = gruppe.map((z) => ({ ...z, zeile: z.zeile + dz, spalte: z.spalte + ds }));
  if (!ziele.every((z) => passtInsRaster(z, k))) return false;
  const rest = k.zellen.filter((z) => !gruppe.includes(z));
  const verdraengt = rest.filter((z) => ziele.some((x) => ueberlappt(z, x)));
  const fest: Bereich[] = [...ziele, ...rest.filter((z) => !verdraengt.includes(z))];
  const tausch: [Zelle, Ort][] = [];
  for (const z of verdraengt) {
    // Erst der Platz gegenueber, sonst irgendeine frei gewordene Zelle
    const orte: Ort[] = [[z.zeile - dz, z.spalte - ds], ...vorher.flatMap(zellenVon).map(ortVon)];
    const frei = orte.find(([zeile, spalte]) => {
      const hier = { ...z, zeile, spalte };
      return passtInsRaster(hier, k) && !fest.some((f) => ueberlappt(f, hier));
    });
    if (!frei) return false;
    fest.push({ ...z, zeile: frei[0], spalte: frei[1] });
    tausch.push([z, frei]);
  }
  gruppe.forEach((z, i) => ([z.zeile, z.spalte] = [ziele[i].zeile, ziele[i].spalte]));
  tausch.forEach(([z, ort]) => ([z.zeile, z.spalte] = ort));
  return true;
}

export type Richtung = "oben" | "unten" | "rechts";

export const RICHTUNGEN: { id: Richtung; label: string }[] = [
  { id: "unten", label: "nach unten" },
  { id: "oben", label: "nach oben" },
  { id: "rechts", label: "nach rechts" },
];

/** Naechste freie Stelle in einer Richtung, am Rand geht es in der naechsten Spalte bzw. Zeile weiter. */
export function weiter(k: Koffer, von: Bereich, richtung: Richtung, breite: number): Ort | null {
  let zeile = von.zeile;
  let spalte = von.spalte + (richtung === "rechts" ? von.spalten - 1 : 0);
  for (let n = 0; n < k.zeilen * k.spalten; n++) {
    if (richtung === "rechts") {
      if (++spalte >= k.spalten) [spalte, zeile] = [0, (zeile + 1) % k.zeilen];
    } else {
      zeile += richtung === "unten" ? 1 : -1;
      if (zeile < 0 || zeile >= k.zeilen) {
        zeile = richtung === "unten" ? 0 : k.zeilen - 1;
        spalte = (spalte + 1) % k.spalten;
      }
    }
    const hier = { zeile, spalte, zeilen: 1, spalten: breite };
    if (passtInsRaster(hier, k) && !k.zellen.some((z) => ueberlappt(z, hier))) return [zeile, spalte];
  }
  return null;
}

/** Naechste Zelle ohne Inhalt, auch eine leere verbundene; `null` = Blatt ist voll. */
export const naechsteLeere = (k: Koffer, von: Bereich, richtung: Richtung): Ort | null =>
  weiter({ ...k, zellen: k.zellen.filter((z) => z.zeichen || z.text) }, von, richtung, 1);

/** Erste Zelle ohne Inhalt, von der Ecke aus, in der die Richtung beginnt. */
export const ersteLeere = (k: Koffer, richtung: Richtung): Ort | null => {
  const vor = richtung === "oben" ? { zeile: k.zeilen, spalte: 0 } : { zeile: 0, spalte: 0 };
  const start = { ...vor, zeilen: 1, spalten: 1 };
  if (richtung === "unten") start.zeile = -1;
  if (richtung === "rechts") start.spalte = -1;
  return naechsteLeere(k, start, richtung);
};

export interface FuellOptionen {
  richtung: "spalten" | "zeilen";
  vonOben: boolean;
  vonLinks: boolean;
  /** Je Kategorie eine neue Spalte bzw. Zeile beginnen. */
  jeKategorie: boolean;
}

/** Zeichen fuer das automatische Fuellen. */
export interface FuellZeichen {
  id: string;
  kategorie: string;
  breite: number;
}

/** Setzt Zeichen der Reihe nach in freie Zellen; liefert die Anzahl der platzierten. */
export function fuelle(k: Koffer, zeichen: FuellZeichen[], o: FuellOptionen, neu: (b: Bereich, id: string) => Zelle): number {
  const senkrecht = o.richtung === "spalten";
  const [bahnen, laenge] = senkrecht ? [k.spalten, k.zeilen] : [k.zeilen, k.spalten];
  let bahn = 0;
  let schritt = 0;
  let kategorie: string | null = null;
  let anzahl = 0;
  for (const z of zeichen) {
    if (o.jeKategorie && kategorie !== null && z.kategorie !== kategorie && schritt > 0) {
      bahn++;
      schritt = 0;
    }
    kategorie = z.kategorie;
    // Ein Zeichen, das nirgends mehr passt, darf den schmaleren danach nicht den Platz nehmen
    let [b, s] = [bahn, schritt];
    for (; b < bahnen; ) {
      if (s >= laenge) {
        b++;
        s = 0;
        continue;
      }
      const zeile = senkrecht ? s : b;
      const spalte = senkrecht ? b : s;
      s++;
      const hier: Bereich = {
        zeile: o.vonOben ? zeile : k.zeilen - 1 - zeile,
        spalte: o.vonLinks ? spalte : k.spalten - spalte - z.breite,
        zeilen: 1,
        spalten: z.breite,
      };
      if (!passtInsRaster(hier, k) || k.zellen.some((x) => ueberlappt(x, hier))) continue;
      k.zellen.push(neu(hier, z.id));
      [bahn, schritt] = [b, s];
      anzahl++;
      break;
    }
  }
  return anzahl;
}

/** Nummer eines Koffers wie in tz_core (`Uebersicht::nummer`). */
export const nummer = (u: Uebersicht, index: number): string =>
  u.koffer[index].nummer.trim() || automatischeNummer(u, index);

export const automatischeNummer = (u: Uebersicht, index: number): string =>
  `${u.bezeichnung} ${index + 1} von ${u.koffer.length}`;

/** Masse des Blatts und seiner Zellen in mm (wie `Koffer::geometrie` in tz_core). */
export interface BlattGeometrie {
  breite: number;
  hoehe: number;
  rasterX: number;
  rasterY: number;
  zelleB: number;
  zelleH: number;
  masse: BlattMasse;
}

export function geometrie(k: Koffer, info: UebersichtInfo): BlattGeometrie {
  const masse = info.formate.find((f) => f.format === k.format) ?? info.formate[0];
  const [breite, hoehe] = k.querformat ? [masse.hoehe_mm, masse.breite_mm] : [masse.breite_mm, masse.hoehe_mm];
  return {
    breite,
    hoehe,
    rasterX: masse.rand_mm,
    rasterY: masse.rand_mm + masse.kopf_mm,
    zelleB: (breite - 2 * masse.rand_mm) / k.spalten,
    zelleH: (hoehe - 2 * masse.rand_mm - masse.kopf_mm) / k.zeilen,
    masse,
  };
}

// Dateien -------------------------------------------------------------------------------------

const istObjekt = (x: unknown): x is Record<string, unknown> => typeof x === "object" && x !== null && !Array.isArray(x);

let laufendeNr = 0;
/** Eindeutige Kennung fuer Projekte und Zeichen, auch ueber mehrere Sitzungen. */
export const neueId = (): string => `${Date.now().toString(36)}${(laufendeNr++).toString(36)}`;

/** Uebergeordneter Ordner einer Vorlage, wenn die Datei keine Kategorie nennt. */
function ordnerVon(v: VorlageRef): string {
  if (v.art !== "datei") return "";
  const teile = v.pfad.split(/[\\/]/);
  return teile[teile.length - 2] ?? "";
}

/** Liest eine Projektdatei (`*.tzdg.json`); `null` = keine Projektdatei. */
export function projektAusDatei(datei: string, daten: unknown, werk: DruckConfig): UebersichtProjekt | null {
  if (!istObjekt(daten) || daten.format !== "tzdg-session" || !istObjekt(daten.config) || !Array.isArray(daten.posten))
    return null;
  const s = daten as unknown as Session;
  if (!s.posten.every((p) => istObjekt(p) && istObjekt(p.vorlage))) return null;
  return {
    id: neueId(),
    name: datei.replace(/(\.tzdg)?\.json$/i, ""),
    herkunft: "projekt",
    config: fuelleLuecken(s.config, werk),
    zeichen: s.posten.map((p) => zeichenAusPosten(p)),
  };
}

function zeichenAusPosten(p: Omit<Posten, "id" | "kategorie"> & { kategorie?: string }): UebersichtZeichen {
  return {
    id: neueId(),
    name: p.name,
    kategorie: p.kategorie ?? ordnerVon(p.vorlage),
    vorlage: p.vorlage,
    modus: p.modus,
    text: p.text ?? null,
    grafik_position: p.grafik_position ?? "mittig",
    grafik_max_mm: p.grafik_max_mm ?? null,
    drei_zeilen: p.drei_zeilen ?? false,
  };
}

/** Zeichen direkt aus dem Katalog (ohne Projekt): nur die Grafik. */
export const zeichenAusVorlage = (v: VorlageInfo, kategorie: string): UebersichtZeichen => ({
  id: neueId(),
  name: v.name,
  kategorie,
  vorlage: v.vorlage,
  modus: "ohne_text",
  text: null,
  grafik_position: "mittig",
  grafik_max_mm: null,
  drei_zeilen: false,
});

/** Liest eine Uebersichtsdatei; wirft mit einer Meldung fuer den Benutzer. */
export function uebersichtAusDatei(daten: unknown, info: UebersichtInfo, werk: DruckConfig): Uebersicht {
  if (!istObjekt(daten) || daten.format !== info.session_format || !istObjekt(daten.uebersicht))
    throw new Error("Das ist keine Übersichtsdatei des Druckgenerators.");
  if (typeof daten.version !== "number" || daten.version > info.session_version)
    throw new Error("Die Datei stammt aus einer neueren Programmversion. Bitte aktualisiere das Programm.");
  const u = fuelleLuecken((daten as unknown as UebersichtSession).uebersicht, info.standard);
  const koffer = info.standard.koffer[0];
  return {
    ...u,
    projekte: u.projekte.map((p) => ({ ...p, config: fuelleLuecken(p.config, werk) })),
    koffer: u.koffer.map((k) => ({
      ...fuelleLuecken(k, koffer),
      zellen: (k.zellen ?? []).map((z) => fuelleLuecken(z, info.standard_zelle)),
    })),
  };
}
