<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { onDestroy } from "svelte";
  import { api, fehlerText } from "../lib/api";
  import { spiel, vorlagenSchluessel } from "../lib/spiel.svelte";
  import { findeKategorie, store } from "../lib/store.svelte";
  import type {
    DruckConfig,
    ExportBericht,
    Fortschritt,
    Kategorie,
    Spielart,
    SpielVorschauAntwort,
    VorlageInfo,
  } from "../lib/types";
  import Miniatur from "./Miniatur.svelte";

  let { schliessen }: { schliessen: () => void } = $props();

  /** Aufloesung der Seitenvorschau und der vergroesserten Ansicht (dpi). */
  const VORSCHAU_DPI = 90;
  const GROSS_DPI = 200;
  const VORSCHAU_VERZOEGERUNG_MS = 300;
  const MINIATUR_PX = 96;
  const AUSWAHL_MINIATUR_PX = 36; // muss zur Breite von .mini-klein passen

  // ---------------------------------------------------------------------------------------------
  // Auswahl der Zeichen
  // ---------------------------------------------------------------------------------------------

  let kategoriePfad = $state("");
  let suche = $state("");

  /** Kategorien als flache Liste fuer das Auswahlfeld (eingerueckt nach Tiefe). */
  function flach(k: Kategorie, tiefe = 0): { pfad: string; label: string }[] {
    const eigene = { pfad: k.pfad, label: `${" ".repeat(tiefe)}${k.name} (${k.anzahl_gesamt})` };
    return [eigene, ...k.unterkategorien.flatMap((u) => flach(u, tiefe + 1))];
  }

  function sammle(k: Kategorie | null): VorlageInfo[] {
    return k ? [...k.vorlagen, ...k.unterkategorien.flatMap(sammle)] : [];
  }

  const kategorien = $derived(store.katalog ? flach(store.katalog) : []);
  const vorlagen = $derived.by(() => {
    const alle = sammle(findeKategorie(store.katalog, kategoriePfad));
    const s = suche.trim().toLowerCase();
    return s ? alle.filter((v) => v.name.toLowerCase().includes(s)) : alle;
  });

  /** Klick auf ein Zeichen: entfernen oder hinzufuegen (ggf. nach Rueckfrage zur Anzahl). */
  async function umschalten(v: VorlageInfo): Promise<void> {
    if (spiel.enthaelt(v)) {
      spiel.entfernen(v);
      return;
    }
    if (spiel.auswahl.length >= spiel.anzahl && !spiel.automatischErhoehen) {
      const neu = spiel.auswahl.length + 1;
      const antwort = await store.fragen(
        "Mehr Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben und bereits ${spiel.auswahl.length} ausgewählt. ` +
          `Soll die Anzahl auf ${neu} erhöht werden?`,
        [
          { id: "nein", label: "Nicht hinzufügen" },
          { id: "ja", label: `Auf ${neu} erhöhen`, primaer: true },
          { id: "immer", label: "Erhöhen, nicht mehr fragen" },
        ],
      );
      if (antwort === "nein") return;
      if (antwort === "immer") spiel.automatischErhoehen = true;
    }
    spiel.hinzufuegen(v);
    if (spiel.auswahl.length > spiel.anzahl) spiel.anzahl = spiel.auswahl.length;
  }

  async function auswahlLeeren(): Promise<void> {
    if (await store.bestaetigen("Auswahl leeren", "Alle gewählten Zeichen entfernen?", "Leeren")) spiel.leeren();
  }

  function artWechseln(art: Spielart): void {
    spiel.art = art;
    // Ohne Auswahl gilt wieder der Standard der neuen Spielart
    if (spiel.auswahl.length === 0) spiel.anzahlManuell = false;
    seite = 0;
    bericht = null;
  }

  // ---------------------------------------------------------------------------------------------
  // Standard-Anzahl und Quiz-Spalten
  // ---------------------------------------------------------------------------------------------

  /** Obergrenze der Quiz-Spalten (A4 quer); der Kern prueft sie ebenfalls. */
  const QUIZ_SPALTEN_MAX = 12;
  const QUIZ_SPALTEN_STANDARD = 8;

  $effect(() => {
    // Standard der Spielart (Memory: mind. 2 volle Seitenbloecke, Quiz: 1 volle Seite) folgt den Einstellungen
    const art = spiel.art;
    const config = $state.snapshot(store.config) as DruckConfig;
    api
      .spielRaster(art, config, 0)
      .then((r) => {
        if (art === spiel.art && !spiel.anzahlManuell) spiel.anzahl = r.standard_anzahl;
      })
      .catch(() => {});
  });

  function spaltenGeaendert(): void {
    const c = store.config.spiel;
    const n = Math.round(Number(c.quiz_spalten));
    c.quiz_spalten = Number.isFinite(n) ? Math.min(QUIZ_SPALTEN_MAX, Math.max(1, n)) : QUIZ_SPALTEN_STANDARD;
    store.speichern();
  }

  // ---------------------------------------------------------------------------------------------
  // Vorschau (Seiten blaettern, Klick vergroessert)
  // ---------------------------------------------------------------------------------------------

  let seite = $state(0);
  let vorschau = $state<SpielVorschauAntwort | null>(null);
  let vorschauFehler = $state<string | null>(null);
  let laedt = $state(false);
  let lauf = 0;

  $effect(() => {
    // Alles Gelesene hier loest eine neue Vorschau aus: Auswahl, Namen, Spielart, Einstellungen, Seite
    const art = spiel.art;
    const zeichen = spiel.zeichen();
    const config = $state.snapshot(store.config) as DruckConfig;
    const nr = seite;
    if (zeichen.length === 0) {
      vorschau = null;
      vorschauFehler = null;
      return;
    }
    const timer = setTimeout(async () => {
      const mein = ++lauf;
      laedt = true;
      try {
        const v = await api.spielVorschau(art, zeichen, config, nr, VORSCHAU_DPI);
        if (mein !== lauf) return;
        vorschau = v;
        vorschauFehler = null;
        if (nr >= v.seiten.length) seite = v.seiten.length - 1;
      } catch (e) {
        if (mein !== lauf) return;
        vorschau = null;
        vorschauFehler = fehlerText(e);
      } finally {
        if (mein === lauf) laedt = false;
      }
    }, VORSCHAU_VERZOEGERUNG_MS);
    return () => clearTimeout(timer);
  });

  const seitenAnzahl = $derived(vorschau?.seiten.length ?? 0);

  let gross = $state(false);
  let grossBild = $state<string | null>(null);
  let grossVoll = $state(false);

  async function vergroessern(): Promise<void> {
    gross = true;
    grossVoll = false;
    grossBild = null;
    try {
      const v = await api.spielVorschau(
        spiel.art,
        spiel.zeichen(),
        $state.snapshot(store.config) as DruckConfig,
        seite,
        GROSS_DPI,
      );
      grossBild = v.bild;
    } catch (e) {
      gross = false;
      vorschauFehler = fehlerText(e);
    }
  }

  // ---------------------------------------------------------------------------------------------
  // Drucken (Export als PDF)
  // ---------------------------------------------------------------------------------------------

  let exportLaeuft = $state(false);
  let fortschritt = $state<Fortschritt | null>(null);
  let bericht = $state<ExportBericht | null>(null);
  let exportFehler = $state<string | null>(null);

  let abmelden: (() => void) | null = null;
  api.aufFortschritt((f) => (fortschritt = f)).then((u) => (abmelden = u));
  onDestroy(() => abmelden?.());

  async function zielWaehlen(): Promise<void> {
    const o = await open({ directory: true, defaultPath: store.ausgabeOrdner, title: "Ausgabeordner wählen" });
    if (typeof o === "string" && store.einstellungen) {
      store.einstellungen.ausgabe_ordner = o;
      store.speichern();
    }
  }

  /** Fragt bei abweichender Anzahl nach; `true` = drucken. */
  async function anzahlPruefen(): Promise<boolean> {
    const n = spiel.auswahl.length;
    if (spiel.status === "zu_wenig") {
      const a = await store.fragen(
        "Weniger Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben, aber nur ${n} ausgewählt. Trotzdem drucken?`,
        [
          { id: "zurueck", label: "Weitere auswählen" },
          { id: "drucken", label: "Trotzdem drucken", primaer: true },
        ],
      );
      return a === "drucken";
    }
    if (spiel.status === "zu_viel") {
      const a = await store.fragen(
        "Mehr Zeichen als angegeben",
        `Du hast ${spiel.anzahl} Zeichen angegeben, aber ${n} ausgewählt. Soll die Anzahl auf ${n} erhöht werden?`,
        [
          { id: "zurueck", label: "Zurück" },
          { id: "drucken", label: `Auf ${n} erhöhen und drucken`, primaer: true },
        ],
      );
      if (a !== "drucken") return false;
      spiel.anzahl = n;
    }
    return true;
  }

  async function drucken(): Promise<void> {
    if (!(await anzahlPruefen())) return;
    exportLaeuft = true;
    exportFehler = null;
    bericht = null;
    fortschritt = null;
    try {
      bericht = await api.spielExportieren(
        spiel.auftrag($state.snapshot(store.config) as DruckConfig, store.ausgabeOrdner),
      );
    } catch (e) {
      exportFehler = fehlerText(e);
    } finally {
      exportLaeuft = false;
    }
  }

  function zu(): void {
    if (!exportLaeuft) schliessen();
  }

  const aktuelleSeite = $derived(vorschau?.seiten[seite] ?? "");
  const statusText = $derived(
    spiel.status === "zu_wenig"
      ? `${spiel.auswahl.length} von ${spiel.anzahl} gewählt – es fehlen noch ${spiel.anzahl - spiel.auswahl.length}`
      : spiel.status === "zu_viel"
        ? `${spiel.auswahl.length} von ${spiel.anzahl} gewählt – ${spiel.auswahl.length - spiel.anzahl} mehr als angegeben`
        : `${spiel.auswahl.length} von ${spiel.anzahl} gewählt`,
  );
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key !== "Escape" || store.rueckfrage) return;
    if (gross) gross = false;
    else zu();
  }}
/>

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && zu()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="spiel-titel">
    <header>
      <h3 id="spiel-titel">Spiele</h3>
      <div class="segment" role="group" aria-label="Spielart">
        {#each store.info?.spiele ?? [] as s (s.id)}
          <button class:aktiv={spiel.art === s.id} onclick={() => artWechseln(s.id)} disabled={exportLaeuft}>
            {s.label}
          </button>
        {/each}
      </div>
      <span class="spacer"></span>
      <button class="ghost" onclick={zu} disabled={exportLaeuft} aria-label="Schließen">✕</button>
    </header>

    <div class="kopf">
      <span class="muted beschreibung">{store.info?.spiele.find((s) => s.id === spiel.art)?.beschreibung}</span>
      <label class="anzahl">
        <span>Anzahl Zeichen</span>
        <input
          type="number"
          min="1"
          step="1"
          bind:value={spiel.anzahl}
          oninput={() => (spiel.anzahlManuell = true)}
          disabled={exportLaeuft}
        />
      </label>
      {#if spiel.art === "quiz"}
        <label class="anzahl" title="Spalten der Quizseite (A, B, C …); die Zeilen ergeben sich aus der Anzahl">
          <span>Spalten</span>
          <input
            type="number"
            min="1"
            max={QUIZ_SPALTEN_MAX}
            step="1"
            bind:value={store.config.spiel.quiz_spalten}
            onchange={spaltenGeaendert}
            disabled={exportLaeuft}
          />
        </label>
      {/if}
      <span class="status" class:warn={spiel.status !== "passt"}>{statusText}</span>
    </div>

    <div class="inhalt">
      <section class="spalte waehlen">
        <div class="leiste">
          <select bind:value={kategoriePfad} aria-label="Kategorie">
            {#each kategorien as k (k.pfad)}<option value={k.pfad}>{k.label}</option>{/each}
          </select>
          <input type="text" placeholder="Suchen…" bind:value={suche} aria-label="Vorlagen durchsuchen" />
        </div>
        <div class="liste">
          {#if vorlagen.length === 0}
            <p class="muted leer">Keine Vorlagen gefunden.</p>
          {:else}
            <div class="grid">
              {#each vorlagen as v (vorlagenSchluessel(v))}
                <button
                  class="kachel"
                  class:gewaehlt={spiel.enthaelt(v)}
                  onclick={() => umschalten(v)}
                  disabled={exportLaeuft}
                  title={spiel.enthaelt(v) ? `${v.name} – Klick entfernt das Zeichen` : `${v.name} – Klick wählt das Zeichen`}
                >
                  <Miniatur vorlage={v} px={MINIATUR_PX} />
                  <span class="name">{v.name}</span>
                  {#if spiel.enthaelt(v)}<span class="haken" aria-hidden="true">✓</span>{/if}
                </button>
              {/each}
            </div>
          {/if}
        </div>
      </section>

      <section class="spalte auswahl">
        <div class="leiste">
          <strong>Auswahl</strong>
          <span class="muted">{spiel.auswahl.length}</span>
          <span class="spacer"></span>
          <button onclick={auswahlLeeren} disabled={spiel.auswahl.length === 0 || exportLaeuft}>Leeren</button>
        </div>
        <div class="liste">
          {#if spiel.auswahl.length === 0}
            <p class="muted leer">Wähle links die Zeichen aus. Der Name auf der Karte lässt sich hier korrigieren.</p>
          {:else}
            {#each spiel.auswahl as z, i (vorlagenSchluessel(z.info))}
              <div class="eintrag">
                <span class="nr muted">{i + 1}</span>
                <span class="mini-klein"><Miniatur vorlage={z.info} px={AUSWAHL_MINIATUR_PX} /></span>
                <input
                  type="text"
                  bind:value={z.name}
                  placeholder={vorschau?.namen[i] ?? z.info.name}
                  title="Name auf der Karte (leer = Dateiname)"
                  aria-label="Name auf der Karte für {z.info.name}"
                  disabled={exportLaeuft}
                />
                <button class="ghost icon" onclick={() => spiel.entfernen(z.info)} disabled={exportLaeuft} aria-label="{z.info.name} entfernen">✕</button>
              </div>
            {/each}
          {/if}
        </div>
      </section>

      <section class="spalte vorschau">
        <div class="leiste">
          <button onclick={() => (seite = Math.max(0, seite - 1))} disabled={seite <= 0} aria-label="Vorherige Seite">‹</button>
          <span class="seitenname">{aktuelleSeite || "Vorschau"}</span>
          <button onclick={() => (seite = Math.min(seitenAnzahl - 1, seite + 1))} disabled={seite >= seitenAnzahl - 1} aria-label="Nächste Seite">›</button>
          <span class="muted">{seitenAnzahl > 0 ? `Seite ${seite + 1} von ${seitenAnzahl}` : ""}</span>
        </div>
        <div class="liste bild">
          {#if vorschauFehler}
            <div class="hinweis fehler">{vorschauFehler}</div>
          {:else if vorschau}
            <button class="bildknopf" onclick={vergroessern} title="Klick vergrößert die Seite" class:aktualisiert={laedt}>
              <img src={vorschau.bild} alt="Vorschau: {aktuelleSeite}" />
            </button>
            <p class="muted klein">
              {vorschau.spalten} × {vorschau.zeilen} = {vorschau.pro_seite} Zeichen pro Seite · {vorschau.seiten.length} Seite(n) ·
              Klick auf die Seite vergrößert sie
            </p>
            {#each vorschau.hinweise as h, i (i)}
              <div class="hinweis">#{h.position} {h.zeichen}: {h.hinweis.text}</div>
            {/each}
          {:else}
            <p class="muted leer">Sobald Zeichen gewählt sind, erscheint hier die Vorschau der Druckbögen.</p>
          {/if}
        </div>
      </section>
    </div>

    <footer>
      <div class="ziel">
        <span class="muted">Ziel:</span>
        <code title={store.ausgabeOrdner}>{store.ausgabeOrdner}</code>
        <button onclick={zielWaehlen} disabled={exportLaeuft}>Ändern…</button>
      </div>
      {#if exportLaeuft}
        <div class="fortschritt">
          <progress max={fortschritt?.gesamt ?? 1} value={fortschritt?.fertig ?? 0}></progress>
          <span class="muted">{fortschritt?.schritt ?? "Starte …"}</span>
        </div>
        <button onclick={() => api.exportAbbrechen()}>Abbrechen</button>
      {/if}
      {#if exportFehler}<div class="hinweis fehler">{exportFehler}</div>{/if}
      {#if bericht}
        <div class="ergebnis">
          <strong>Fertig:</strong> {bericht.anzahl_seiten} Seiten in {(bericht.dauer_ms / 1000).toFixed(1)} s
          <button onclick={() => api.pfadOeffnen(bericht!.dateien[0])}>PDF öffnen</button>
          <button onclick={() => api.pfadOeffnen(bericht!.ordner)}>Ordner öffnen</button>
          {#if bericht.session_datei}
            <span class="muted">Session gespeichert: {bericht.session_datei.split(/[\\/]/).pop()}</span>
          {/if}
        </div>
      {/if}
      <span class="spacer"></span>
      <button onclick={zu} disabled={exportLaeuft}>Schließen</button>
      <button class="primary" onclick={drucken} disabled={exportLaeuft || spiel.auswahl.length === 0}>
        Drucken (PDF erstellen)
      </button>
    </footer>
  </div>
</div>

{#if gross}
  <div class="gross" role="presentation" onclick={(e) => e.target === e.currentTarget && (gross = false)}>
    <div class="gross-leiste">
      <strong>{aktuelleSeite}</strong>
      <span class="muted">Klick auf die Seite wechselt zwischen „Einpassen“ und „Originalgröße“ · Esc schließt</span>
      <span class="spacer"></span>
      <button onclick={() => (gross = false)}>Schließen</button>
    </div>
    <div class="gross-bild" class:voll={grossVoll}>
      {#if grossBild}
        <button class="bildknopf" onclick={() => (grossVoll = !grossVoll)} aria-label="Zoom wechseln">
          <img src={grossBild} alt="Vergrößerte Seite: {aktuelleSeite}" class:voll={grossVoll} />
        </button>
      {:else}
        <span class="muted">Lade …</span>
      {/if}
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(1280px, calc(100vw - 32px));
    height: calc(100vh - 48px);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  header,
  footer,
  .kopf {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    flex-wrap: wrap;
  }
  header {
    border-bottom: 1px solid var(--border);
  }
  footer {
    border-top: 1px solid var(--border);
  }
  .kopf {
    border-bottom: 1px solid var(--border);
    background: var(--panel-2);
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .segment {
    display: flex;
  }
  .segment button {
    border-radius: 0;
    margin-left: -1px;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
    margin-left: 0;
  }
  .segment button:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button.aktiv {
    background: var(--accent);
    color: var(--accent-text);
    border-color: var(--accent);
  }
  .beschreibung {
    flex: 1;
    min-width: 260px;
    font-size: 13px;
  }
  .anzahl {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .anzahl input {
    width: 72px;
  }
  .status {
    font-size: 13px;
    font-weight: 600;
    color: var(--ok);
  }
  .status.warn {
    color: var(--warn);
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(260px, 1fr) minmax(240px, 300px) minmax(300px, 1fr);
    gap: 1px;
    background: var(--border);
  }
  .spalte {
    background: var(--panel);
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .leiste {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
  }
  .leiste select {
    flex: 1;
    min-width: 0;
  }
  .leiste input[type="text"] {
    width: 130px;
  }
  .liste {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px;
  }
  .leer {
    padding: 8px;
  }
  .klein {
    font-size: 12px;
    margin: 6px 0;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 8px;
  }
  .kachel {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px;
    background: var(--panel-2);
    white-space: normal;
  }
  .kachel.gewaehlt {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
    background: var(--accent-soft);
  }
  .name {
    font-size: 12px;
    line-height: 1.25;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    word-break: break-word;
  }
  .haken {
    position: absolute;
    top: 6px;
    right: 6px;
    background: var(--accent);
    color: var(--accent-text);
    border-radius: 50%;
    width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    font-size: 12px;
  }
  .eintrag {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
  }
  .eintrag input {
    flex: 1;
    min-width: 0;
  }
  .mini-klein {
    flex: none;
    width: 36px;
  }
  .nr {
    width: 22px;
    text-align: right;
    font-size: 12px;
  }
  .seitenname {
    font-weight: 600;
    flex: 1;
    text-align: center;
  }
  .bild {
    text-align: center;
  }
  .bildknopf {
    border: 1px solid var(--border);
    background: #fff;
    padding: 0;
    cursor: zoom-in;
    max-width: 100%;
  }
  .bildknopf img {
    display: block;
    max-width: 100%;
    height: auto;
  }
  .bildknopf.aktualisiert {
    opacity: 0.6;
  }
  .ziel {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    flex: 1 1 280px;
  }
  code {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
  }
  .fortschritt {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 160px;
  }
  progress {
    width: 100%;
  }
  .ergebnis {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    color: var(--ok);
  }
  .gross {
    position: fixed;
    inset: 0;
    z-index: 25;
    background: rgba(10, 16, 24, 0.82);
    display: flex;
    flex-direction: column;
    padding: 12px;
    gap: 8px;
  }
  .gross-leiste {
    display: flex;
    align-items: center;
    gap: 12px;
    color: #fff;
  }
  .gross-leiste button {
    color: var(--text);
  }
  .gross-leiste .muted {
    color: #c5cdd8;
  }
  .gross-bild {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .gross-bild.voll {
    overflow: auto;
    place-items: start center;
  }
  .gross-bild .bildknopf {
    max-height: 100%;
    cursor: zoom-in;
  }
  .gross-bild.voll .bildknopf {
    max-height: none;
  }
  .gross-bild img {
    max-height: calc(100vh - 80px);
    max-width: calc(100vw - 24px);
    width: auto;
    height: auto;
  }
  .gross-bild img.voll {
    max-height: none;
    max-width: none;
    cursor: zoom-out;
  }
</style>
