// Filtern, Sortieren und Gruppieren der Zeichen fuer Liste (PC) und Auswahl (Telefon).

import type { Layout, UebersichtProjekt } from "./types";
import { uebersicht, type ZeichenEintrag } from "./uebersicht.svelte";

export type StandFilter = "alle" | "offen" | "platziert" | "fehlt" | "ausgeblendet";
export type LayoutFilter = "alle" | Layout;
export type Sortierung = "kategorie" | "name" | "offen" | "platziert";

export const LAYOUT_FILTER: { id: LayoutFilter; label: string }[] = [
  { id: "alle", label: "S1 und S2" },
  { id: "s2", label: "S2 einfach" },
  { id: "s1", label: "S1 doppelt" },
];

export const SORTIERUNGEN: { id: Sortierung; label: string }[] = [
  { id: "kategorie", label: "Nach Kategorie" },
  { id: "name", label: "Nach Name" },
  { id: "offen", label: "Nicht platzierte zuerst" },
  { id: "platziert", label: "Platzierte zuerst" },
];

export interface ZeichenGruppe {
  projekt: UebersichtProjekt;
  /** Bei Sortierung nach Kategorie je Kategorie ein Teil, sonst einer ohne Titel. */
  teile: { kategorie: string | null; eintraege: ZeichenEintrag[] }[];
}

const passtZumStand = (e: ZeichenEintrag, f: StandFilter): boolean => {
  if (uebersicht.ausgeblendet(e.zeichen) !== (f === "ausgeblendet")) return false;
  if (f === "ausgeblendet") return true;
  if (f === "fehlt") return uebersicht.fehlt(e.zeichen.id);
  if (f === "alle") return true;
  return uebersicht.platziert(e.zeichen.id) === (f === "platziert");
};

const passtZumLayout = (e: ZeichenEintrag, f: LayoutFilter): boolean => f === "alle" || e.projekt.config.layout === f;

/** Filter nach Stand mit Anzahl, passend zum gewaehlten Schildtyp. */
export function standFilter(layout: LayoutFilter): { id: StandFilter; label: string; anzahl: number }[] {
  const liste = [...uebersicht.eintraege.values()].filter((e) => passtZumLayout(e, layout));
  const zaehle = (id: StandFilter, label: string) => ({
    id,
    label,
    anzahl: liste.filter((e) => passtZumStand(e, id)).length,
  });
  return [zaehle("alle", "Alle"), zaehle("offen", "Offen"), zaehle("platziert", "Platziert"), zaehle("fehlt", "Fehlt")];
}

/** Ids aller Zeichen in den Gruppen. */
export const zeichenIds = (liste: ZeichenGruppe[]): string[] =>
  liste.flatMap((g) => g.teile.flatMap((t) => t.eintraege.map((e) => e.zeichen.id)));

export function gruppen(
  stand: StandFilter,
  layout: LayoutFilter,
  suche: string,
  sortierung: Sortierung,
): ZeichenGruppe[] {
  const s = suche.trim().toLowerCase();
  const deutsch = new Intl.Collator("de", { numeric: true });
  const platziert = (e: ZeichenEintrag) => Number(uebersicht.platziert(e.zeichen.id));
  return uebersicht.stand.projekte.flatMap((projekt): ZeichenGruppe[] => {
    const eintraege = projekt.zeichen
      .map((zeichen): ZeichenEintrag => ({ zeichen, projekt }))
      .filter(
        (e) =>
          passtZumStand(e, stand) &&
          passtZumLayout(e, layout) &&
          `${e.zeichen.name} ${e.zeichen.kategorie} ${e.zeichen.text ?? ""}`.toLowerCase().includes(s),
      );
    if (eintraege.length === 0) return [];
    if (sortierung === "kategorie") {
      const nach = new Map<string, ZeichenEintrag[]>();
      for (const e of eintraege) nach.set(e.zeichen.kategorie, [...(nach.get(e.zeichen.kategorie) ?? []), e]);
      const teile = [...nach]
        .sort((a, b) => deutsch.compare(a[0], b[0]))
        .map(([kategorie, liste]) => ({ kategorie: kategorie || "Ohne Kategorie", eintraege: liste }));
      return [{ projekt, teile }];
    }
    if (sortierung === "name") eintraege.sort((a, b) => deutsch.compare(a.zeichen.name, b.zeichen.name));
    else eintraege.sort((a, b) => (sortierung === "offen" ? 1 : -1) * (platziert(a) - platziert(b)));
    return [{ projekt, teile: [{ kategorie: null, eintraege }] }];
  });
}

export const layoutName = (l: Layout): string => l.toUpperCase();

/** Ueberschrift einer Gruppe in der Liste. */
export const gruppenTitel = (p: UebersichtProjekt): string =>
  p.herkunft === "entfernt" ? `${p.name} (Projekt entfernt, Zeichen behalten)` : p.name;
