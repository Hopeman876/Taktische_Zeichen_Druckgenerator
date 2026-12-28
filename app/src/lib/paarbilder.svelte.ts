// Dauerhaft hinterlegte Bilder zu den Zeichen (Server: crates/tz-server/src/paarbilder.rs). Im
// Online-Memory zeigt die zweite Karte eines Paares dann das Bild statt des Namens.

import { webAnfrage } from "./api";
import type { VorlageInfo, VorlageRef } from "./types";

/** Laengste Kante beim Hochladen; der Server bewahrt dieselbe Groesse auf (GROSS_PX). */
const KANTE_PX = 1200;
const JPEG_QUALITAET = 0.9;

export interface Paarbild {
  /** Schluessel: Pfad relativ zum Vorlagenordner. */
  vorlage: string;
  /** Pfad wie im Katalog; `null` = die Vorlage gibt es nicht mehr. */
  pfad: string | null;
  /** Unix-Millisekunden. */
  geaendert: number;
}

/**
 * Bild im Browser verkleinern (spart Uebertragung, dreht Handyfotos richtig herum) und als Base64
 * liefern. Durchsichtige Stellen werden weiss.
 */
async function verkleinert(datei: Blob): Promise<string> {
  const adresse = URL.createObjectURL(datei);
  try {
    const bild = new Image();
    bild.src = adresse;
    try {
      await bild.decode();
    } catch {
      throw new Error("Dieses Bild kann der Browser nicht öffnen. Bitte JPG oder PNG verwenden.");
    }
    const faktor = Math.min(1, KANTE_PX / Math.max(bild.naturalWidth, bild.naturalHeight));
    const flaeche = document.createElement("canvas");
    flaeche.width = Math.max(1, Math.round(bild.naturalWidth * faktor));
    flaeche.height = Math.max(1, Math.round(bild.naturalHeight * faktor));
    const stift = flaeche.getContext("2d");
    if (!stift) throw new Error("Das Bild konnte nicht verkleinert werden.");
    stift.fillStyle = "#fff";
    stift.fillRect(0, 0, flaeche.width, flaeche.height);
    stift.drawImage(bild, 0, 0, flaeche.width, flaeche.height);
    return flaeche.toDataURL("image/jpeg", JPEG_QUALITAET).split(",")[1];
  } finally {
    URL.revokeObjectURL(adresse);
  }
}

class PaarbilderZustand {
  liste = $state<Paarbild[]>([]);
  #nachPfad = $derived(new Map(this.liste.flatMap((b) => (b.pfad === null ? [] : [[b.pfad, b] as const]))));

  async laden(): Promise<void> {
    this.liste = await webAnfrage<Paarbild[]>("GET", "/api/memory/bilder");
  }

  fuer(v: VorlageInfo): Paarbild | undefined {
    return this.fuerVorlage(v.vorlage);
  }

  fuerVorlage(v: VorlageRef): Paarbild | undefined {
    return v.art === "datei" ? this.#nachPfad.get(v.pfad) : undefined;
  }

  /** Bild hinterlegen oder ersetzen. */
  async hinterlegen(pfad: string, datei: Blob): Promise<void> {
    const bild = await verkleinert(datei);
    await this.uebernehmen(pfad, bild);
  }

  /** Bild aus einer Set-Datei (Base64) unveraendert hinterlegen; der Server prueft und verkleinert es. */
  async uebernehmen(pfad: string, bild: string): Promise<void> {
    this.#einsetzen(await webAnfrage<Paarbild>("POST", "/api/memory/bilder", { pfad, bild }));
  }

  /** Bild in der aufbewahrten Groesse als Base64, fuer eine Set-Datei. */
  async gross(b: Paarbild): Promise<string> {
    const antwort = await fetch(`${paarbildAdresse(b)}&gross=true`, { credentials: "same-origin" });
    if (!antwort.ok) throw new Error(`Das Bild zu „${b.vorlage}“ ist nicht lesbar (Fehler ${antwort.status}).`);
    const inhalt = await antwort.blob();
    return new Promise((fertig, fehler) => {
      const leser = new FileReader();
      leser.onload = () => fertig(String(leser.result).split(",")[1]);
      leser.onerror = () => fehler(new Error(`Das Bild zu „${b.vorlage}“ ist nicht lesbar.`));
      leser.readAsDataURL(inhalt);
    });
  }

  #einsetzen(neu: Paarbild): void {
    this.liste = [...this.liste.filter((b) => b.vorlage !== neu.vorlage), neu].sort((a, b) =>
      a.vorlage.localeCompare(b.vorlage, "de"),
    );
  }

  async entfernen(b: Paarbild): Promise<void> {
    await webAnfrage<{ ok: boolean }>("POST", "/api/memory/bilder/entfernen", { vorlage: b.vorlage });
    this.liste = this.liste.filter((x) => x.vorlage !== b.vorlage);
  }
}

export const paarbilder = new PaarbilderZustand();

/** Adresse des Bildes; `v` wechselt mit jeder Fassung, damit der Browser nichts Altes zeigt. */
export function paarbildAdresse(b: Paarbild): string {
  return `/api/memory/bilder/bild?vorlage=${encodeURIComponent(b.vorlage)}&v=${b.geaendert}`;
}
