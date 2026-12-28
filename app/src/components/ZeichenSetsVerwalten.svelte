<script lang="ts">
  // Gespeicherte Zeichen-Sets verwalten: importieren (auch aus Projekten), exportieren, umbenennen und
  // loeschen, ohne ein Set vorher laden zu muessen (die aktuelle Auswahl bleibt unberuehrt).
  import { fehlerText, istSpieleServer, istWeb, zeichenSets, type ZeichenSet, type ZeichenSetInhalt } from "../lib/api";
  import { paarbilder } from "../lib/paarbilder.svelte";
  import { jsonDateienOeffnen, jsonSpeichernUnter, PROJEKT_ODER_SET_FILTER, SET_FILTER, type JsonDatei } from "../lib/plattform";
  import {
    alsSpielZeichen,
    fehlendeListe,
    setDatei,
    setDateiname,
    vorlagenAufloesen,
    zeichenAusDatei,
    type GelesenesZeichen,
  } from "../lib/setdatei";
  import { store } from "../lib/store.svelte";

  let { schliessen, geaendert }: { schliessen: () => void; geaendert: () => void } = $props();

  /** Laengster Name eines Sets (wie MAX_NAME in crates/tz-befehle/src/sets.rs). */
  const MAX_NAME = 60;
  const MS_JE_SEKUNDE = 1000;

  let sets = $state<ZeichenSet[] | null>(null);
  let fehler = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let laeuft = $state(false);
  /** Set, das gerade umbenannt wird, und der neue Name. */
  let bearbeitet = $state<number | null>(null);
  let neuerName = $state("");

  async function laden(): Promise<void> {
    try {
      sets = await zeichenSets.liste();
    } catch (e) {
      fehler = fehlerText(e);
    }
  }
  void laden();

  function zeit(sekunden: number): string {
    return new Date(sekunden * MS_JE_SEKUNDE).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" });
  }

  function umbenennenStarten(s: ZeichenSet): void {
    exportWahl = null;
    bearbeitet = s.id;
    neuerName = s.name;
  }

  async function umbenennen(e: SubmitEvent, s: ZeichenSet): Promise<void> {
    e.preventDefault();
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      const r = await zeichenSets.umbenennen(s.id, neuerName);
      bearbeitet = null;
      meldung = `Set „${s.name}“ heißt jetzt „${r.name}“`;
      geaendert();
      await laden();
    } catch (err) {
      fehler = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  async function loeschen(s: ZeichenSet): Promise<void> {
    if (laeuft) return;
    const ok = await store.bestaetigen(
      "Set löschen",
      `Set „${s.name}“ (${s.anzahl} Zeichen) löschen? Die aktuelle Auswahl bleibt erhalten.`,
      "Löschen",
    );
    if (!ok) return;
    laeuft = true;
    fehler = null;
    try {
      await zeichenSets.loeschen(s.id);
      meldung = `Set „${s.name}“ gelöscht`;
      geaendert();
      await laden();
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  // Export --------------------------------------------------------------------------------------

  /** Gibt es hier hinterlegte Memory-Bilder? */
  const mitBildern = istSpieleServer || (istWeb && !!store.info?.online_memory);
  /** Set mit Bildern, vor dessen Export die Auswahl "mit Bildern" offen ist. */
  let exportWahl = $state.raw<{ inhalt: ZeichenSetInhalt; bilder: number } | null>(null);
  let bilderMitnehmen = $state(false);

  async function exportStarten(s: ZeichenSet): Promise<void> {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    meldung = null;
    exportWahl = null;
    try {
      const inhalt = await zeichenSets.laden(s.id, store.vorlagenOrdner);
      if (mitBildern) await paarbilder.laden();
      const bilder = mitBildern ? inhalt.zeichen.filter((z) => paarbilder.fuerVorlage(z.vorlage)).length : 0;
      if (bilder > 0) {
        bilderMitnehmen = false;
        exportWahl = { inhalt, bilder };
      } else await schreiben(inhalt, false);
    } catch (e) {
      fehler = fehlerText(e);
    } finally {
      laeuft = false;
    }
  }

  async function exportieren(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (laeuft || !exportWahl) return;
    laeuft = true;
    fehler = null;
    try {
      await schreiben(exportWahl.inhalt, bilderMitnehmen);
      exportWahl = null;
    } catch (err) {
      fehler = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }

  async function schreiben(inhalt: ZeichenSetInhalt, bilder: boolean): Promise<void> {
    const daten = await setDatei(inhalt, async (v) => {
      const b = bilder ? paarbilder.fuerVorlage(v) : undefined;
      return b ? paarbilder.gross(b) : null;
    });
    const ziel = await jsonSpeichernUnter(daten, setDateiname(inhalt.name), SET_FILTER);
    if (ziel) meldung = `Set „${inhalt.name}“ exportiert: ${ziel}`;
  }

  // Import --------------------------------------------------------------------------------------

  async function importieren(): Promise<void> {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    meldung = null;
    const fertig: string[] = [];
    const probleme: string[] = [];
    try {
      for (const d of await jsonDateienOeffnen(PROJEKT_ODER_SET_FILTER)) {
        try {
          const ergebnis = await dateiImportieren(d);
          if (ergebnis) fertig.push(ergebnis);
        } catch (e) {
          probleme.push(`${d.name}: ${fehlerText(e)}`);
        }
      }
    } catch (e) {
      probleme.push(fehlerText(e));
    } finally {
      laeuft = false;
    }
    if (fertig.length > 0) {
      meldung = fertig.join("\n");
      geaendert();
      await laden();
    }
    if (probleme.length > 0) fehler = probleme.join("\n");
  }

  /** Name fuer das neue Set: bei vergebenem Namen fragen; `null` = abgebrochen. */
  async function nameWaehlen(wunsch: string): Promise<string | null> {
    const kurz = (n: string, platz: number): string => [...n].slice(0, platz).join("").trim();
    const name = kurz(wunsch.replace(/\s+/g, " ").trim(), MAX_NAME) || "Set";
    // Frisch lesen: Jemand anderes oder die vorige Datei kann den Namen inzwischen belegt haben
    const vergeben = new Set((await zeichenSets.liste()).map((s) => s.name.toLowerCase()));
    if (!vergeben.has(name.toLowerCase())) return name;
    let nr = 2;
    const nummeriert = (): string => `${kurz(name, MAX_NAME - String(nr).length - 1)} ${nr}`;
    while (vergeben.has(nummeriert().toLowerCase())) nr++;
    const a = await store.fragen("Name schon vergeben", `Ein Set „${name}“ gibt es schon.`, [
      { id: "abbrechen", label: "Überspringen" },
      { id: "ersetzen", label: "Ersetzen" },
      { id: "neu", label: `Als „${nummeriert()}“ speichern`, primaer: true },
    ]);
    return a === "abbrechen" ? null : a === "ersetzen" ? name : nummeriert();
  }

  async function dateiImportieren(d: JsonDatei): Promise<string | null> {
    const datei = zeichenAusDatei(d);
    const { gefunden, fehlend } = await vorlagenAufloesen(datei.zeichen);
    if (gefunden.length === 0)
      throw new Error(fehlend.length > 0 ? "Keine der Vorlagen gibt es hier im Vorlagenordner." : "Die Datei enthält keine Zeichen.");
    const name = await nameWaehlen(datei.name);
    if (name === null) return null;
    const zeichen = alsSpielZeichen(gefunden);
    await zeichenSets.speichern(name, zeichen, store.vorlagenOrdner);
    const teile = [`Set „${name}“ importiert (${zeichen.length} Zeichen).`];
    if (fehlend.length > 0) teile.push(`Übersprungen, weil die Vorlage hier fehlt:\n${fehlendeListe(fehlend)}`);
    const bilder = gefunden.filter((z) => z.bild !== null);
    if (bilder.length > 0) teile.push(await bilderUebernehmen(bilder));
    return teile.join("\n");
  }

  /** Memory-Bilder der Set-Datei hinterlegen. Vorhandene bleiben, ausser der Benutzer ersetzt sie. */
  async function bilderUebernehmen(zeichen: GelesenesZeichen[]): Promise<string> {
    if (!mitBildern) return `${zeichen.length} Memory-Bilder nicht übernommen, hier gibt es kein Online-Memory.`;
    await paarbilder.laden();
    const belegt = zeichen.filter((z) => paarbilder.fuerVorlage(z.vorlage)).length;
    let ersetzen = false;
    if (belegt > 0) {
      const a = await store.fragen(
        "Bilder schon vorhanden",
        `Zu ${belegt} Zeichen ist hier schon ein Memory-Bild hinterlegt. Es gilt für alle Spiele auf diesem Server.`,
        [
          { id: "behalten", label: "Vorhandene behalten", primaer: true },
          { id: "ersetzen", label: "Ersetzen" },
        ],
      );
      ersetzen = a === "ersetzen";
    }
    let anzahl = 0;
    const probleme: string[] = [];
    for (const z of zeichen) {
      if (z.vorlage.art !== "datei" || z.bild === null) continue;
      if (!ersetzen && paarbilder.fuerVorlage(z.vorlage)) continue;
      try {
        await paarbilder.uebernehmen(z.vorlage.pfad, z.bild);
        anzahl++;
      } catch (e) {
        probleme.push(`Bild zu ${z.name}: ${fehlerText(e)}`);
      }
    }
    return [`${anzahl} Memory-Bilder übernommen.`, ...probleme].join("\n");
  }

  function taste(e: KeyboardEvent): void {
    if (e.key !== "Escape" || store.rueckfrage) return;
    if (bearbeitet !== null) bearbeitet = null;
    else if (exportWahl) exportWahl = null;
    else schliessen();
  }
</script>

<svelte:window onkeydown={taste} />

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && schliessen()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="sets-titel">
    <header>
      <h3 id="sets-titel">Zeichen-Sets verwalten</h3>
      <span class="spacer"></span>
      <button class="ghost" onclick={schliessen} aria-label="Schließen">✕</button>
    </header>

    <div class="inhalt">
      {#if fehler}<div class="hinweis fehler">{fehler}</div>{/if}
      {#if meldung}<div class="hinweis">{meldung}</div>{/if}
      {#if sets === null}
        {#if !fehler}<p class="muted">Lade …</p>{/if}
      {:else if sets.length === 0}
        <p class="muted">
          Es gibt keine gespeicherten Sets. Mit „Importieren…“ übernimmst du Set-Dateien und die Zeichen aus Projekten
          (*.tzdg.json).
        </p>
      {:else}
        <ul class="liste">
          {#each sets as s (s.id)}
            <li>
              {#if bearbeitet === s.id}
                <form class="umbenennen" onsubmit={(e) => umbenennen(e, s)}>
                  <!-- svelte-ignore a11y_autofocus -->
                  <input bind:value={neuerName} maxlength={MAX_NAME} aria-label="Neuer Name des Sets" autofocus />
                  <button class="primary" type="submit" disabled={laeuft || neuerName.trim() === ""}>Speichern</button>
                  <button type="button" onclick={() => (bearbeitet = null)}>Abbrechen</button>
                </form>
              {:else if exportWahl?.inhalt.id === s.id}
                <form class="exportwahl" onsubmit={exportieren}>
                  <strong>{s.name}</strong>
                  <label>
                    <input type="checkbox" bind:checked={bilderMitnehmen} />
                    {exportWahl.bilder === 1 ? "1 Memory-Bild" : `${exportWahl.bilder} Memory-Bilder`} mitnehmen
                  </label>
                  <span class="muted klein">Die Datei wird dadurch größer, und du gibst die Bilder mit ihr weiter.</span>
                  <div class="knoepfe">
                    <button class="primary" type="submit" disabled={laeuft}>Exportieren</button>
                    <button type="button" onclick={() => (exportWahl = null)}>Abbrechen</button>
                  </div>
                </form>
              {:else}
                <div class="text">
                  <strong>{s.name}</strong>
                  <span class="muted klein">{s.anzahl} Zeichen · geändert {zeit(s.geaendert)}</span>
                </div>
                <div class="knoepfe">
                  <button onclick={() => exportStarten(s)} disabled={laeuft}>Exportieren</button>
                  <button onclick={() => umbenennenStarten(s)} disabled={laeuft}>Umbenennen</button>
                  <button class="gefahr" onclick={() => loeschen(s)} disabled={laeuft}>Löschen</button>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <footer>
      <button onclick={importieren} disabled={laeuft} title="Set-Dateien oder Projekte (*.tzdg.json) als Set übernehmen">
        Importieren…
      </button>
      <span class="spacer"></span>
      <button onclick={schliessen}>Schließen</button>
    </footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(10, 16, 24, 0.45);
    display: grid;
    place-items: center;
    z-index: 20;
    padding: 12px;
  }
  .dialog {
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
    width: min(560px, 100%);
    max-height: calc(100dvh - 24px);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
  }
  header {
    border-bottom: 1px solid var(--border);
  }
  footer {
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .liste li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    flex-wrap: wrap;
  }
  .liste li + li {
    border-top: 1px solid var(--border);
  }
  .text {
    flex: 1;
    min-width: 180px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .klein {
    font-size: 12px;
  }
  .knoepfe,
  .umbenennen {
    display: flex;
    gap: 6px;
  }
  .umbenennen {
    flex: 1;
    flex-wrap: wrap;
  }
  .umbenennen input {
    flex: 1;
    min-width: 160px;
  }
  .gefahr {
    color: var(--danger);
  }
  .exportwahl {
    flex: 1;
    display: grid;
    gap: 6px;
  }
  .exportwahl label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .hinweis {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
</style>
