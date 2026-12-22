<script lang="ts">
  // Bereich „Sortierkoffer beschriften“: Uebersichtsblaetter und seitliche Beschriftungen.
  import { onDestroy, untrack, type Snippet } from "svelte";
  import logo from "../../src-tauri/icons/Logo.png";
  import { api, fehlerText } from "../lib/api";
  import { jsonOeffnen, jsonSpeichernUnter, type DateiFilter } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { ziehen } from "../lib/uebersichtZiehen.svelte";
  import UebersichtBeschriftungen from "./UebersichtBeschriftungen.svelte";
  import UebersichtBlatt from "./UebersichtBlatt.svelte";
  import UebersichtDialog from "./UebersichtDialog.svelte";
  import UebersichtEigenschaften from "./UebersichtEigenschaften.svelte";
  import UebersichtExport from "./UebersichtExport.svelte";
  import UebersichtFuellen from "./UebersichtFuellen.svelte";
  import UebersichtListe from "./UebersichtListe.svelte";
  import UebersichtProjekte from "./UebersichtProjekte.svelte";
  import UebersichtTelefon from "./UebersichtTelefon.svelte";
  import UebersichtVorlagen from "./UebersichtVorlagen.svelte";
  import UebersichtZeichenWahl from "./UebersichtZeichenWahl.svelte";

  let { schmal, gesperrt, hilfe }: {
    /** Telefon-Layout. */
    schmal: boolean;
    /** Ein Dialog der App oder eine Tour liegt darueber: keine Tastenkuerzel. */
    gesperrt: boolean;
    hilfe: Snippet;
  } = $props();

  type Dialog = "projekte" | "vorlagen" | "fuellen" | "export" | "menue" | "zeichen" | "zelle" | "blatt";
  let dialog = $state<Dialog | null>(null);
  const zu = () => (dialog = null);

  // Eine aeltere Meldung wuerde die Knoepfe des Dialogs verdecken
  $effect(() => {
    if (dialog) untrack(() => (uebersicht.meldung = null));
  });

  const ZOOM = [
    { wert: 0, label: "Einpassen" },
    { wert: 1, label: "100 %" },
    { wert: 1.5, label: "150 %" },
    { wert: 2, label: "200 %" },
  ];
  /** Vergroesserung am Telefon: Zellen sind dann gut lesbar, das Blatt laesst sich schieben. */
  const ZOOM_TELEFON = 0.75;
  let zoom = $state(0);

  let schriften = $state.raw<string[]>([]);
  api
    .schriften()
    .then((s) => (schriften = s))
    .catch(() => {});

  const u = $derived(uebersicht.stand);
  const wort = $derived(u.bezeichnung);

  const DATEI_FILTER: DateiFilter[] = [
    { name: "Übersicht für Sortierkoffer", extensions: ["tzdg-uebersicht.json", "json"] },
  ];

  /** Fragt nach, wenn ungespeicherte Aenderungen verloren gingen. */
  async function darfErsetzen(titel: string): Promise<boolean> {
    if (!uebersicht.geaendert || uebersicht.leer) return true;
    return store.bestaetigen(titel, "Die aktuelle Übersicht wird ersetzt. Nicht gespeicherte Änderungen gehen verloren.", "Weiter");
  }

  async function neu(): Promise<void> {
    zu();
    if (await darfErsetzen("Neue Übersicht")) uebersicht.neu();
  }

  async function oeffnen(): Promise<void> {
    zu();
    if (!(await darfErsetzen("Übersicht öffnen"))) return;
    try {
      const daten = await jsonOeffnen<unknown>(DATEI_FILTER);
      if (daten === null) return;
      uebersicht.laden(daten);
      uebersicht.melden("Übersicht geöffnet.");
    } catch (e) {
      uebersicht.melden(`Übersicht nicht geöffnet: ${fehlerText(e)}`);
    }
  }

  async function speichern(): Promise<void> {
    zu();
    const stand = u;
    try {
      const pfad = await jsonSpeichernUnter(uebersicht.session(), `Uebersicht${uebersicht.info.session_endung}`, DATEI_FILTER);
      if (!pfad) return;
      if (uebersicht.stand === stand) uebersicht.geaendert = false;
      uebersicht.melden(`Übersicht gespeichert: ${pfad}`);
    } catch (e) {
      uebersicht.melden(`Übersicht nicht gespeichert: ${fehlerText(e)}`);
    }
  }

  function loeschen(): void {
    zu();
    uebersicht.kofferLoeschen();
  }

  const hinweis = $derived.by((): string => {
    const g = uebersicht.gewaehlt;
    if (uebersicht.verschieben) return "Klicke auf die Zelle, in die das Ausgewählte soll.";
    if (uebersicht.eintraege.size === 0) return "Füge links ein Projekt hinzu. Seine Zeichen ordnest du dann auf dem Blatt an.";
    if (uebersicht.auswahl.size === 0) return "Zieh ein Zeichen von links auf das Blatt, oder klicke zuerst auf eine Zelle.";
    if (g.length > 1) return `${g.length} belegte Zellen ausgewählt. Zieh sie gemeinsam an eine andere Stelle, oder drücke Entf zum Entfernen.`;
    if (g.length === 1) return `„${uebersicht.nameVon(g[0])}“ ausgewählt. Zieh es an eine andere Stelle, oder drücke Entf zum Entfernen.`;
    if (uebersicht.auswahl.size > 1) return "Leere Zellen ausgewählt. „Verbinden“ macht daraus eine große Zelle.";
    const [zeile, spalte] = uebersicht.ziel!;
    return `Spalte ${spalte + 1}, Zeile ${zeile + 1} ist frei. Klicke links bei einem Zeichen auf „Einsetzen“, oder schreibe rechts einen Text.`;
  });

  const PFEILE: Record<string, [number, number]> = {
    ArrowUp: [-1, 0],
    ArrowDown: [1, 0],
    ArrowLeft: [0, -1],
    ArrowRight: [0, 1],
  };

  function taste(e: KeyboardEvent): void {
    if (dialog || gesperrt || store.rueckfrage) return;
    // Im Textfeld gelten die Kuerzel des Browsers
    if ((e.target as HTMLElement).closest("input:not([type=checkbox]), textarea, select")) return;
    const strg = e.ctrlKey || e.metaKey;
    const buchstabe = e.key.toLowerCase();
    if (strg && buchstabe === "z") {
      e.preventDefault();
      if (e.shiftKey) uebersicht.wiederholen();
      else uebersicht.rueckgaengig();
    } else if (strg && buchstabe === "y") {
      e.preventDefault();
      uebersicht.wiederholen();
    } else if (uebersicht.ansicht !== "blaetter") return;
    else if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      uebersicht.leeren();
    } else if (e.key === "Escape") {
      if (uebersicht.verschieben) uebersicht.verschieben = false;
      else uebersicht.auswaehlen([]);
    } else if (PFEILE[e.key] && (e.target as HTMLElement).closest(".raster")) {
      e.preventDefault();
      ziehen.pfeil(...PFEILE[e.key]);
    }
  }

  // Beim Verlassen keinen halben Modus behalten
  onDestroy(() => {
    uebersicht.verschieben = false;
    uebersicht.mehrfach = false;
  });
</script>

<svelte:window onkeydown={taste} />

{#snippet verlauf()}
  <button
    onclick={() => uebersicht.rueckgaengig()}
    disabled={!uebersicht.rueckgaengigText}
    title={uebersicht.rueckgaengigText ? `${uebersicht.rueckgaengigText} zurücknehmen (Strg+Z)` : "Nichts zum Zurücknehmen"}
  >
    <b aria-hidden="true">↶</b> Rückgängig
  </button>
  <button
    onclick={() => uebersicht.wiederholen()}
    disabled={!uebersicht.wiederholenText}
    title={uebersicht.wiederholenText ? `${uebersicht.wiederholenText} wiederholen (Strg+Y)` : "Nichts zum Wiederholen"}
  >
    <b aria-hidden="true">↷</b>{schmal ? "" : " Wiederholen"}
    {#if schmal}<span class="nur-vorlesen">Wiederholen</span>{/if}
  </button>
{/snippet}

<div class="seite" class:schmal>
  <header class="leiste">
    <button class="zur-startseite" onclick={() => (uebersicht.offen = false)} title="Zurück zur Startseite" data-tour="zur-startseite">
      <img src={logo} alt="" />{schmal ? "" : "Startseite"}
      {#if schmal}<span class="nur-vorlesen">Startseite</span>{/if}
    </button>
    {#if !schmal}<strong class="titel">Sortierkoffer beschriften</strong>{/if}
    <div class="segment" role="group" aria-label="Ansicht" data-tour="uebersicht-ansicht">
      {#each [["blaetter", "Blätter"], ["beschriftungen", "Beschriftungen"]] as const as [id, label] (id)}
        <button class:aktiv={uebersicht.ansicht === id} aria-pressed={uebersicht.ansicht === id} onclick={() => (uebersicht.ansicht = id)}>
          {label}
        </button>
      {/each}
    </div>
    <span class="spacer"></span>
    {#if schmal}
      <button onclick={() => (dialog = "menue")} data-tour="uebersicht-dateien">Menü</button>
    {:else}
      <div class="gruppe" data-tour="uebersicht-dateien">
        <button onclick={neu}>Neu</button>
        <button onclick={oeffnen}>Übersicht öffnen…</button>
        <button onclick={speichern}>Übersicht speichern…</button>
      </div>
      <button class="primary" onclick={() => (dialog = "export")} data-tour="uebersicht-export">Exportieren…</button>
    {/if}
    {@render hilfe()}
  </header>

  {#if schmal}
    <div class="koffer" data-tour="uebersicht-koffer">
      <select
        value={uebersicht.index}
        aria-label="{wort} wählen"
        onchange={(e) => {
          const i = Number(e.currentTarget.value);
          if (i >= 0) uebersicht.kofferWaehlen(i);
          else {
            uebersicht.kofferHinzufuegen();
            e.currentTarget.value = String(uebersicht.index);
          }
        }}
      >
        {#each u.koffer as k, i (i)}
          <option value={i}>{uebersicht.nummer(i)}{k.ueberschrift ? `: ${k.ueberschrift}` : ""}</option>
        {/each}
        <option value={-1}>+ {wort} hinzufügen</option>
      </select>
      {@render verlauf()}
    </div>
  {:else}
    <div class="koffer">
      <div class="gruppe reiter" data-tour="uebersicht-koffer">
        {#if uebersicht.ansicht === "blaetter"}
          {#each u.koffer as k, i (i)}
            <button
              class:aktiv={i === uebersicht.index}
              aria-pressed={i === uebersicht.index}
              title={k.ueberschrift}
              onclick={() => uebersicht.kofferWaehlen(i)}>{k.nummer.trim() || `${wort} ${i + 1}`}</button
            >
          {/each}
          <button onclick={() => uebersicht.kofferHinzufuegen()}>+ {wort}</button>
          {#if u.koffer.length > 1}<button onclick={loeschen}>{wort} löschen</button>{/if}
        {/if}
      </div>
      <span class="spacer"></span>
      <div class="gruppe" data-tour="uebersicht-verlauf">{@render verlauf()}</div>
    </div>
  {/if}

  {#if uebersicht.ansicht === "beschriftungen"}
    <UebersichtBeschriftungen />
  {:else if schmal}
    <div class="telefon">
      <UebersichtBlatt zoom={zoom ? ZOOM_TELEFON : null} />
      <UebersichtTelefon
        vergroessert={zoom > 0}
        vergroessern={() => (zoom = zoom ? 0 : 1)}
        zeichenWaehlen={() => (dialog = "zeichen")}
        zelleBearbeiten={() => (dialog = "zelle")}
        blattEinstellen={() => (dialog = "blatt")}
        projekte={() => (dialog = "projekte")}
      />
    </div>
  {:else}
    <main>
      <UebersichtListe projekte={() => (dialog = "projekte")} vorlagen={() => (dialog = "vorlagen")} />
      <section class="mitte">
        <div class="werkzeuge" data-tour="uebersicht-werkzeuge">
          <button
            class:aktiv={uebersicht.verschieben}
            aria-pressed={uebersicht.verschieben}
            disabled={uebersicht.gewaehlt.length === 0}
            onclick={() => (uebersicht.verschieben = !uebersicht.verschieben)}
          >
            {uebersicht.verschieben ? "Abbrechen" : "Verschieben"}
          </button>
          <button disabled={uebersicht.gewaehlt.length === 0} onclick={() => uebersicht.leeren()}>Entfernen</button>
          <button disabled={!uebersicht.verbindbar} onclick={() => uebersicht.verbinden()}>Verbinden</button>
          <button disabled={!uebersicht.trennbar} onclick={() => uebersicht.trennen()}>Trennen</button>
          <button class:aktiv={uebersicht.mehrfach} aria-pressed={uebersicht.mehrfach} onclick={() => (uebersicht.mehrfach = !uebersicht.mehrfach)}>
            Mehrere wählen
          </button>
          <button onclick={() => (dialog = "fuellen")}>Automatisch füllen…</button>
          <span class="spacer"></span>
          <select bind:value={zoom} aria-label="Zoom">
            {#each ZOOM as x (x.wert)}<option value={x.wert}>{x.label}</option>{/each}
          </select>
        </div>
        <div class="hinweiszeile" role="status">{hinweis}</div>
        <UebersichtBlatt zoom={zoom || null} />
      </section>
      <aside><UebersichtEigenschaften {schriften} /></aside>
    </main>
  {/if}
</div>

{#if uebersicht.meldung}
  <div class="toast" class:schmal class:im-dialog={dialog !== null} role="status">
    <span>{uebersicht.meldung.text}</span>
    {#if uebersicht.meldung.zurueck}
      <button
        onclick={() => {
          uebersicht.meldung = null;
          uebersicht.rueckgaengig();
        }}>Rückgängig</button
      >
    {/if}
  </div>
{/if}

{#if dialog === "projekte"}
  <UebersichtProjekte schliessen={zu} />
{:else if dialog === "vorlagen"}
  <UebersichtVorlagen schliessen={zu} />
{:else if dialog === "fuellen"}
  <UebersichtFuellen schliessen={zu} />
{:else if dialog === "export"}
  <UebersichtExport schliessen={zu} />
{:else if dialog === "zeichen" && uebersicht.ziel}
  <UebersichtZeichenWahl schliessen={zu} projekte={() => (dialog = "projekte")} />
{:else if dialog === "zelle" || dialog === "blatt"}
  <UebersichtDialog titel={dialog === "zelle" ? "Zelle bearbeiten" : "Blatt einstellen"} schliessen={zu} voll>
    <div class="formular"><UebersichtEigenschaften teil={dialog} {schriften} /></div>
    {#snippet knoepfe()}<button class="primary fertig" onclick={zu}>Fertig</button>{/snippet}
  </UebersichtDialog>
{:else if dialog === "menue"}
  <UebersichtDialog titel="Sortierkoffer beschriften" schliessen={zu}>
    <div class="menue">
      <button class="primary" onclick={() => (dialog = "export")}>Exportieren…</button>
      <button onclick={() => (dialog = "projekte")}>Projekte…</button>
      <button onclick={() => (dialog = "vorlagen")}>Zeichen aus den Vorlagen…</button>
      <button onclick={() => (dialog = "blatt")}>Blatt einstellen</button>
      <button onclick={() => (dialog = "fuellen")}>Automatisch füllen…</button>
      <button onclick={oeffnen}>Übersicht öffnen…</button>
      <button onclick={speichern}>Übersicht speichern…</button>
      <button onclick={neu}>Neue Übersicht</button>
      {#if u.koffer.length > 1}
        <button class="weg" onclick={loeschen}>{uebersicht.nummer(uebersicht.index)} löschen</button>
      {/if}
    </div>
    {#snippet knoepfe()}<button onclick={zu}>Schließen</button>{/snippet}
  </UebersichtDialog>
{/if}

<style>
  .seite {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
  }
  .leiste,
  .koffer,
  .gruppe,
  .werkzeuge {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .leiste {
    gap: 12px;
    flex-wrap: wrap;
  }
  .reiter {
    flex-wrap: wrap;
    min-width: 0;
  }
  .koffer .gruppe:last-child {
    flex: none;
  }
  .zur-startseite {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 11px 2px 6px;
  }
  .zur-startseite img {
    height: 26px;
    width: auto;
  }
  .titel {
    font-size: 15px;
  }
  .segment {
    display: flex;
  }
  .segment button {
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .segment button:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
    margin-right: -1px;
  }
  .aktiv {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-text);
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 330px minmax(0, 1fr) 310px;
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
  }
  .mitte,
  .telefon {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .mitte {
    border-inline: 1px solid var(--border);
  }
  aside {
    overflow: auto;
    min-height: 0;
    background: var(--panel);
  }
  .werkzeuge {
    padding: 8px 10px;
    flex-wrap: wrap;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }
  .hinweiszeile {
    padding: 6px 12px;
    background: var(--accent-soft);
    border-bottom: 1px solid var(--border);
  }
  .toast {
    position: fixed;
    left: 50%;
    bottom: 20px;
    transform: translateX(-50%);
    z-index: 20;
    max-width: min(640px, calc(100vw - 24px));
    width: max-content;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 14px;
    border-radius: 8px;
    background: #1c2430;
    color: #fff;
    box-shadow: var(--shadow);
  }
  .toast button {
    background: transparent;
    border-color: #8fa3b8;
    color: #fff;
  }
  .toast.schmal {
    top: 108px;
    bottom: auto;
    font-size: 15px;
  }
  .toast.im-dialog {
    top: auto;
    bottom: 76px;
  }
  .menue {
    display: grid;
    gap: 8px;
  }
  .menue button {
    min-height: 46px;
    text-align: left;
    font-size: 15px;
  }
  .weg {
    color: var(--danger);
    border-color: var(--danger);
  }
  .fertig {
    flex: 1;
    min-height: 46px;
  }
  .formular {
    margin: -12px -16px;
  }
  .nur-vorlesen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* Telefon */
  .schmal.seite {
    padding: 0;
    gap: 0;
  }
  .schmal .leiste,
  .schmal .koffer {
    padding: 6px 8px;
    gap: 6px;
    flex-wrap: nowrap;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }
  .schmal .leiste button,
  .schmal .koffer button {
    min-height: 40px;
    padding-inline: 9px;
  }
  .schmal .koffer select {
    flex: 1;
    min-width: 0;
    min-height: 40px;
    font-size: 16px;
  }
  .telefon {
    flex: 1;
  }
  @media (max-width: 1100px) {
    main {
      grid-template-columns: 280px minmax(0, 1fr) 270px;
    }
  }
</style>
