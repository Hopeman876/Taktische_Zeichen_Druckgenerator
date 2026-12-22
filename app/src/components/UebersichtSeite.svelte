<script lang="ts">
  // Bereich „Sortierkoffer beschriften“: Uebersichtsblaetter und seitliche Beschriftungen.
  import { onDestroy, untrack, type Snippet } from "svelte";
  import logo from "../../src-tauri/icons/Logo.png";
  import { api, fehlerText, istWeb } from "../lib/api";
  import { jsonSpeichernUnter, UEBERSICHT_FILTER } from "../lib/plattform";
  import { store } from "../lib/store.svelte";
  import type { Gespeichert } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { ziehen } from "../lib/uebersichtZiehen.svelte";
  import { ZOOM_SCHRITT, Zoom } from "../lib/zoom.svelte";
  import SpeichernDialog from "./SpeichernDialog.svelte";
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
  import UebersichtWahl from "./UebersichtWahl.svelte";
  import UebersichtZeichenWahl from "./UebersichtZeichenWahl.svelte";
  import ZoomKnoepfe from "./ZoomKnoepfe.svelte";

  let { schmal, gesperrt, hilfe }: {
    /** Telefon-Layout. */
    schmal: boolean;
    /** Ein Dialog der App oder eine Tour liegt darueber: keine Tastenkuerzel. */
    gesperrt: boolean;
    hilfe: Snippet;
  } = $props();

  type Dialog = 
    | "projekte"
    | "vorlagen"
    | "fuellen"
    | "export"
    | "menue"
    | "zeichen"
    | "zelle"
    | "blatt"
    | "oeffnen"
    | "speichern";
  let dialog = $state<Dialog | null>(null);
  const zu = () => (dialog = null);

  // Eine aeltere Meldung wuerde die Knoepfe des Dialogs verdecken
  $effect(() => {
    if (dialog) untrack(() => (uebersicht.meldung = null));
  });

  /** Vergroesserung am Telefon: Zellen sind dann gut lesbar, das Blatt laesst sich schieben. */
  const ZOOM_TELEFON = 0.75;
  const zoom = new Zoom();

  let schriften = $state.raw<string[]>([]);
  api
    .schriften()
    .then((s) => (schriften = s))
    .catch(() => {});

  const u = $derived(uebersicht.stand);
  const wort = $derived(u.bezeichnung);
  const belegt = $derived(uebersicht.koffer.zellen.length);

  async function neu(): Promise<void> {
    zu();
    if (await uebersicht.darfErsetzen("Neue Übersicht")) uebersicht.neu();
  }

  const alsDatei = (name: string): Promise<string | null> =>
    jsonSpeichernUnter(uebersicht.session(), `${name}${uebersicht.info.session_endung}`, UEBERSICHT_FILTER);

  /** Web-App: Dialog mit Name; PC-App: Datei speichern. */
  async function speichern(): Promise<void> {
    if (istWeb) {
      dialog = "speichern";
      return;
    }
    zu();
    const stand = u;
    try {
      const pfad = await alsDatei(uebersicht.name || "Uebersicht");
      if (!pfad) return;
      const datei = pfad.split(/[\\/]/).pop() ?? pfad;
      uebersicht.gesichert(stand, uebersicht.nameAusDatei(datei));
      uebersicht.melden(`Übersicht gespeichert: ${pfad}`);
    } catch (e) {
      uebersicht.melden(`Übersicht nicht gespeichert: ${fehlerText(e)}`);
    }
  }

  /** Legt die Uebersicht auf dem Server ab. */
  async function ablegen(name: string, ueberschreiben: boolean): Promise<Gespeichert> {
    const stand = u;
    const g = await api.uebersichtSpeichern(name, uebersicht.session(), ueberschreiben);
    uebersicht.gesichert(stand, g.name, await serverStand(g.name));
    return g;
  }

  /** Zeitpunkt, zu dem die Uebersicht auf dem Server zuletzt gespeichert wurde (0 = gibt es nicht). */
  const serverStand = async (name: string): Promise<number> =>
    (await api.uebersichtenListe()).find((e) => e.name === name)?.geaendert ?? 0;

  /**
   * Strg + S: In der Web-App ohne Dialog, wenn die Uebersicht schon einen Namen hat und niemand sonst sie
   * inzwischen gespeichert hat.
   */
  async function schnellSpeichern(): Promise<void> {
    if (!istWeb || !uebersicht.name || !uebersicht.serverStand) return speichern();
    try {
      if ((await serverStand(uebersicht.name)) !== uebersicht.serverStand) return speichern();
      const g = await ablegen(uebersicht.name, true);
      uebersicht.melden(`Übersicht gespeichert: ${g.name}`);
    } catch (e) {
      uebersicht.melden(`Übersicht nicht gespeichert: ${fehlerText(e)}`);
    }
  }

  function loeschen(): void {
    zu();
    uebersicht.kofferLoeschen();
  }

  /** Name und Speicherstand der geoeffneten Uebersicht. */
  const geoeffnet = $derived.by((): string => {
    if (uebersicht.leer && !uebersicht.name) return "Neue Übersicht";
    const name = uebersicht.name || "Ohne Namen";
    return uebersicht.geaendert ? `${name} (nicht gespeichert)` : name;
  });

  const hinweis = $derived.by((): string => {
    const g = uebersicht.gewaehlt;
    if (uebersicht.verschieben) return "Klicke auf die Zelle, in die das Ausgewählte soll.";
    if (uebersicht.eintraege.size === 0) return "Füge links ein Projekt hinzu. Seine Zeichen ordnest du dann auf dem Blatt an.";
    if (uebersicht.auswahl.size === 0) return "Zieh ein Zeichen von links auf das Blatt, oder klicke auf „Einsetzen“. Ein Klick auf Zeichen wählt mehrere aus.";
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
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      // Sonst bietet der Browser an, die Seite zu speichern
      e.preventDefault();
      if (!dialog && !gesperrt && !store.rueckfrage && !e.repeat) void schnellSpeichern();
      return;
    }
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
    else if (strg && buchstabe === "a") {
      e.preventDefault();
      uebersicht.alleAuswaehlen();
    } else if (!strg && (e.key === "+" || e.key === "-")) {
      void zoom.um(e.key === "+" ? ZOOM_SCHRITT : 1 / ZOOM_SCHRITT);
    } else if (!strg && e.key === "0") {
      zoom.einpassen();
    } else if (e.key === "Delete" || e.key === "Backspace") {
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
    {#if !schmal}
      <div class="titel">
        <strong>Sortierkoffer beschriften</strong>
        <span class="muted" title={uebersicht.name}>{geoeffnet}</span>
      </div>
    {/if}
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
        <button onclick={() => (dialog = "oeffnen")}>Übersicht öffnen…</button>
        <button onclick={speichern} title="Strg+S">Übersicht speichern…</button>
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
          <button onclick={() => uebersicht.kofferDuplizieren()}>Duplizieren</button>
          {#if u.koffer.length > 1}
            <button onclick={() => uebersicht.kofferVerschieben(-1)} disabled={uebersicht.index === 0} title="{wort} nach vorn" aria-label="{wort} nach vorn schieben">◀</button>
            <button
              onclick={() => uebersicht.kofferVerschieben(1)}
              disabled={uebersicht.index === u.koffer.length - 1}
              title="{wort} nach hinten"
              aria-label="{wort} nach hinten schieben">▶</button
            >
            <button onclick={loeschen}>{wort} löschen</button>
          {/if}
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
      <UebersichtBlatt {zoom} />
      <UebersichtTelefon
        vergroessert={zoom.wert !== null}
        vergroessern={() => (zoom.wert = zoom.wert === null ? ZOOM_TELEFON : null)}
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
          {#if uebersicht.mehrfach}
            <button onclick={() => uebersicht.alleAuswaehlen()} disabled={belegt === 0} title="Strg+A">Alle auswählen</button>
            <button onclick={() => uebersicht.auswaehlen([])} disabled={uebersicht.auswahl.size === 0} title="Esc">Alle abwählen</button>
          {/if}
          <button onclick={() => (dialog = "fuellen")}>Automatisch füllen…</button>
          <span class="spacer"></span>
          <ZoomKnoepfe {zoom} />
        </div>
        <div class="hinweiszeile" role="status">{hinweis}</div>
        <UebersichtBlatt {zoom} />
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
{:else if dialog === "oeffnen"}
  <UebersichtWahl fertig={zu} schliessen={zu} />
{:else if dialog === "speichern"}
  <SpeichernDialog
    art="Übersicht"
    vorgabe={uebersicht.name}
    beispiel="z. B. Koffer Zugtrupp"
    vorhandene={() => api.uebersichtenListe()}
    {ablegen}
    {alsDatei}
    fertig={(g) => uebersicht.melden(`Übersicht gespeichert: ${g.name}`)}
    schliessen={zu}
  >
    Die Übersicht liegt danach auf dem Server und steht unter „Übersicht öffnen…“, für alle mit dem Zugangscode.
  </SpeichernDialog>
{:else if dialog === "menue"}
  <UebersichtDialog titel="Sortierkoffer beschriften" schliessen={zu}>
    <p class="geoeffnet muted">{geoeffnet}</p>
    <div class="menue">
      <button class="primary" onclick={() => (dialog = "export")}>Exportieren…</button>
      <button onclick={() => (dialog = "projekte")}>Projekte…</button>
      <button onclick={() => (dialog = "vorlagen")}>Zeichen aus den Vorlagen…</button>
      <button onclick={() => (dialog = "blatt")}>Blatt einstellen</button>
      <button onclick={() => (dialog = "fuellen")}>Automatisch füllen…</button>
      <button onclick={() => (dialog = "oeffnen")}>Übersicht öffnen…</button>
      <button onclick={speichern}>Übersicht speichern…</button>
      <button onclick={neu}>Neue Übersicht</button>
      <button
        onclick={() => {
          zu();
          uebersicht.kofferDuplizieren();
        }}>{uebersicht.nummer(uebersicht.index)} duplizieren</button
      >
      {#if u.koffer.length > 1}
        <div class="paar">
          <button onclick={() => uebersicht.kofferVerschieben(-1)} disabled={uebersicht.index === 0}>◀ Nach vorn</button>
          <button onclick={() => uebersicht.kofferVerschieben(1)} disabled={uebersicht.index === u.koffer.length - 1}>
            Nach hinten ▶
          </button>
        </div>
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
    display: grid;
    line-height: 1.25;
    max-width: 260px;
  }
  .titel strong {
    font-size: 15px;
  }
  .titel span {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .geoeffnet {
    margin: 0;
    overflow-wrap: anywhere;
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
  .paar {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .paar button {
    text-align: center;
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
