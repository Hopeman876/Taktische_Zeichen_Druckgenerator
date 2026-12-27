// Touren von Druckgenerator und Spiele-Server: je Bereich eine eigene. Sie startet beim ersten
// Betreten des Bereichs und laesst sich ueber das ?-Menue wiederholen.

import { istSpieleServer, istWeb } from "./api";
import { store } from "./store.svelte";
import { SPIELE_SERVER_TOUREN, TOUREN, type TourBereich, type TourSchritt } from "./tour";

const LISTE = istSpieleServer ? SPIELE_SERVER_TOUREN : TOUREN;

/** Gesehene Touren in der Web-Version: je Browser, denn die Einstellungen gelten dort fuer alle Nutzer. */
const SPEICHER_SCHLUESSEL = istSpieleServer ? "tzdg-spiele-touren-gesehen" : "tzdg-touren-gesehen";

function ausBrowser(): string[] {
  try {
    const liste: unknown = JSON.parse(localStorage.getItem(SPEICHER_SCHLUESSEL) ?? "[]");
    return Array.isArray(liste) ? liste.filter((x): x is string => typeof x === "string") : [];
  } catch {
    // gesperrter oder unlesbarer Speicher: Touren gelten als nicht gesehen
    return [];
  }
}

class TourenStore {
  /** Laufende Tour. */
  aktiv = $state<TourBereich | null>(null);
  /** Gesehene Touren in der Web-Version (die PC-App speichert sie in settings.json). */
  #imBrowser = $state<string[]>(istWeb ? ausBrowser() : []);

  /** Touren, die es hier gibt (Online-Spiele nur, wenn der Server sie anbietet). */
  get verfuegbar(): TourBereich[] {
    return (Object.keys(LISTE) as TourBereich[]).filter(
      (b) =>
        (b !== "online-bingo" || !!store.info?.online_bingo) &&
        (b !== "online-schiffe" || !!store.info?.online_schiffe) &&
        (b !== "online-memory" || !!store.info?.online_memory),
    );
  }

  name(b: TourBereich): string {
    return LISTE[b]?.name ?? "";
  }

  /** Schritte der laufenden Tour (leer = keine). */
  get schritte(): TourSchritt[] {
    return this.aktiv ? (LISTE[this.aktiv]?.schritte ?? []) : [];
  }

  gesehen(b: TourBereich): boolean {
    return (istWeb ? this.#imBrowser : (store.einstellungen?.touren_gesehen ?? [])).includes(b);
  }

  starten(b: TourBereich): void {
    this.aktiv = b;
  }

  /** Beendet die laufende Tour (auch abgebrochen gilt sie als gesehen). */
  beenden(): void {
    const b = this.aktiv;
    this.aktiv = null;
    if (!b || this.gesehen(b)) return;
    if (istWeb) {
      this.#imBrowser = [...this.#imBrowser, b];
      try {
        localStorage.setItem(SPEICHER_SCHLUESSEL, JSON.stringify(this.#imBrowser));
      } catch {
        // gesperrter Speicher: Die Tour erscheint nach dem naechsten Laden wieder
      }
    } else if (store.einstellungen) {
      store.einstellungen.touren_gesehen = [...store.einstellungen.touren_gesehen, b];
      store.speichern();
    }
  }
}

export const touren = new TourenStore();
