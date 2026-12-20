// Bereitet Druckgenerator und Spiele-Dialog fuer die Tour mit Beispielzeichen vor, damit jede
// Stelle Inhalt zeigt, und stellt danach alles wieder her.

import { vorlagenSchluessel } from "./spiel.svelte";
import { store } from "./store.svelte";
import { beispieleAusKatalog } from "./tourBeispiele";
import type { Kategorie, VorlageInfo } from "./types";

/** Kategorie der generischen Beispielzeichen (nur waehrend der Tour, bei leerem Vorlagenordner). */
const BEISPIEL_KATEGORIE = "Beispielzeichen (Tour)";
const BEISPIEL_PFAD = "#tour-beispiele";
/** So viele Beispielzeichen legt die Tour in einen leeren Auftrag. */
const AUFTRAG_ANZAHL = 4;

/** Pfad der Kategorie, die die Vorlage direkt enthaelt. */
function kategorieMit(k: Kategorie | null, v: VorlageInfo): string | null {
  if (!k) return null;
  const s = vorlagenSchluessel(v);
  if (k.vorlagen.some((x) => vorlagenSchluessel(x) === s)) return k.pfad;
  for (const u of k.unterkategorien) {
    const p = kategorieMit(u, v);
    if (p !== null) return p;
  }
  return null;
}

/**
 * Setzt die Beispiele ein: bei leerem Vorlagenordner als eigene Kategorie, im Druckgenerator
 * (`druckgenerator`) zusaetzlich gewaehlte Kategorie, Vorschau und Auftrag, sofern leer.
 * Liefert die Funktion, die den vorherigen Zustand wiederherstellt.
 */
export function beispieleEinsetzen(beispiele: VorlageInfo[], druckgenerator: boolean): () => void {
  if (beispiele.length === 0) return () => {};
  const vorher = {
    katalog: store.katalog,
    hinweis: store.katalogHinweis,
    pfad: store.kategoriePfad,
    ansicht: store.ansicht,
  };
  const ausOrdner = beispieleAusKatalog(store.katalog).length > 0;
  let pfad = kategorieMit(store.katalog, beispiele[0]);
  if (!ausOrdner) {
    const kat: Kategorie = {
      name: BEISPIEL_KATEGORIE,
      pfad: BEISPIEL_PFAD,
      vorlagen: beispiele,
      unterkategorien: [],
      anzahl_gesamt: beispiele.length,
    };
    const k = store.katalog;
    store.katalog = k
      ? { ...k, unterkategorien: [kat, ...k.unterkategorien], anzahl_gesamt: k.anzahl_gesamt + beispiele.length }
      : { name: "", pfad: "", vorlagen: [], unterkategorien: [kat], anzahl_gesamt: beispiele.length };
    store.katalogHinweis = null;
    pfad = BEISPIEL_PFAD;
  }

  let ansichtGesetzt = false;
  let postenIds: number[] = [];
  if (druckgenerator) {
    if (pfad !== null) store.kategoriePfad = pfad;
    if (!store.ansicht) {
      store.ansicht = {
        art: "vorlage",
        vorlage: beispiele[0],
        kategorie: store.kategorieVon(beispiele[0].vorlage),
        entwurf: store.standardParameter(),
      };
      ansichtGesetzt = true;
    }
    if (store.posten.length === 0) postenIds = store.beispielPostenAnlegen(beispiele.slice(0, AUFTRAG_ANZAHL));
  }

  return () => {
    if (postenIds.length > 0) {
      store.posten = store.posten.filter((p) => !postenIds.includes(p.id));
      store.markiert = store.markiert.filter((id) => !postenIds.includes(id));
      const a = store.ansicht;
      if (a?.art === "posten" && postenIds.includes(a.id)) store.ansicht = null;
    }
    if (ansichtGesetzt && store.ansicht?.art === "vorlage") store.ansicht = vorher.ansicht;
    if (druckgenerator) store.kategoriePfad = vorher.pfad;
    if (!ausOrdner) {
      store.katalog = vorher.katalog;
      store.katalogHinweis = vorher.hinweis;
    }
  };
}
