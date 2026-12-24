<script lang="ts">
  // Leiste unter dem Blatt am Telefon: sagt, was ausgewaehlt ist, und bietet passende Knoepfe an.
  import { uebersicht } from "../lib/uebersicht.svelte";
  import LayoutMarke from "./LayoutMarke.svelte";

  let {
    vergroessert,
    vergroessern,
    zeichenWaehlen,
    zelleBearbeiten,
    blattEinstellen,
    projekte,
  }: {
    vergroessert: boolean;
    vergroessern: () => void;
    zeichenWaehlen: () => void;
    zelleBearbeiten: () => void;
    blattEinstellen: () => void;
    projekte: () => void;
  } = $props();

  const gewaehlt = $derived(uebersicht.gewaehlt);
  const eintrag = $derived(gewaehlt[0]?.zeichen ? uebersicht.eintraege.get(gewaehlt[0].zeichen) : undefined);
  const datei = $derived.by(() => {
    const v = eintrag?.zeichen.vorlage;
    if (!eintrag || !v || v.art !== "datei") return "";
    return (uebersicht.status.get(eintrag.zeichen.id)?.pfad ?? v.pfad).split(/[\\/]/).pop() ?? "";
  });
  const offen = $derived(uebersicht.offeneZeichen.length);
</script>

<div class="leiste" data-tour="uebersicht-telefon">
  {#if uebersicht.verschieben}
    <p><b>Wohin verschieben?</b><br />Tippe auf dem Blatt auf die Zielzelle. Ist sie belegt, wird getauscht.</p>
    <button class="ganz" onclick={() => (uebersicht.verschieben = false)}>Abbrechen</button>
  {:else if uebersicht.mehrfach}
    <p>
      <b>{uebersicht.auswahl.size} {uebersicht.auswahl.size === 1 ? "Zelle" : "Zellen"} ausgewählt.</b><br />
      Tippe weitere Zellen an. Nochmal tippen wählt sie ab.
    </p>
    <button onclick={() => uebersicht.alleAuswaehlen()} disabled={uebersicht.koffer.zellen.length === 0}>Alle auswählen</button>
    <button onclick={() => uebersicht.auswaehlen([])} disabled={uebersicht.auswahl.size === 0}>Alle abwählen</button>
    <button onclick={() => (uebersicht.verschieben = true)} disabled={gewaehlt.length === 0}>Verschieben</button>
    <button onclick={() => uebersicht.verbinden()} disabled={!uebersicht.verbindbar}>Verbinden</button>
    <button class="weg" onclick={() => uebersicht.leeren()} disabled={gewaehlt.length === 0}>Zeichen entfernen</button>
    <button
      class="primary"
      onclick={() => {
        uebersicht.mehrfach = false;
        uebersicht.auswaehlen([]);
      }}>Fertig</button
    >
  {:else if uebersicht.auswahl.size === 0}
    {#if uebersicht.eintraege.size === 0}
      <p><b>Füge zuerst ein Projekt hinzu.</b><br />Seine Zeichen kannst du dann auf dem Blatt anordnen.</p>
      <button class="primary ganz" onclick={projekte}>Projekt hinzufügen…</button>
    {:else}
      <p>
        <b>Tippe auf eine Zelle.</b><br />
        In eine leere setzt du ein Zeichen oder Text ein, eine belegte kannst du ändern.
        {offen > 0 ? `${offen} Zeichen sind noch nicht platziert.` : "Alle Zeichen sind platziert."}
      </p>
    {/if}
    <button onclick={blattEinstellen}>Blatt einstellen</button>
    <button onclick={vergroessern}>{vergroessert ? "Ganzes Blatt" : "Vergrößern"}</button>
  {:else if gewaehlt.length > 0}
    <p>
      <b class="name">{uebersicht.nameVon(gewaehlt[0])}</b>
      {#if eintrag}<LayoutMarke layout={eintrag.projekt.config.layout} />{/if}
      {#if datei}<br /><small>{datei}</small>{/if}
      {#if uebersicht.fehlt(gewaehlt[0].zeichen)}<br /><b class="rot">{uebersicht.info.grafik_fehlt}</b>{/if}
    </p>
    <button onclick={() => (uebersicht.verschieben = true)}>Verschieben</button>
    <button onclick={zeichenWaehlen} disabled={!eintrag && !!gewaehlt[0].text}>
      {eintrag ? "Anderes Zeichen" : "Zeichen einsetzen"}
    </button>
    <button onclick={zelleBearbeiten}>{eintrag ? "Beschriften" : "Text ändern"}</button>
    <button class="weg" onclick={() => uebersicht.leeren()}>{eintrag ? "Zeichen entfernen" : "Text entfernen"}</button>
    {#if uebersicht.trennbar}<button onclick={() => uebersicht.trennen()}>Zelle trennen</button>{/if}
    <button class:ganz={!uebersicht.trennbar} onclick={() => (uebersicht.mehrfach = true)}>Mehrere wählen</button>
  {:else}
    {@const [zeile, spalte] = uebersicht.ziel!}
    <p><b>Spalte {spalte + 1}, Zeile {zeile + 1} ist frei.</b> Was soll hinein?</p>
    <button class="primary ganz" onclick={zeichenWaehlen}>Zeichen einsetzen</button>
    <button onclick={zelleBearbeiten}>Text schreiben</button>
    <button onclick={() => (uebersicht.mehrfach = true)}>Mehrere wählen</button>
  {/if}
</div>

<style>
  .leiste {
    background: var(--panel);
    border-top: 1px solid var(--border);
    padding: 10px 12px calc(10px + env(safe-area-inset-bottom));
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  p {
    grid-column: 1 / -1;
    margin: 0;
    line-height: 1.35;
    overflow-wrap: anywhere;
    font-size: 15px;
  }
  .name {
    font-size: 18px;
  }
  small {
    font-size: 13px;
    color: var(--muted);
  }
  button {
    min-height: 44px;
    padding-inline: 4px;
    font-size: 15px;
  }
  .ganz {
    grid-column: 1 / -1;
  }
  .weg,
  .rot {
    color: var(--danger);
  }
  .weg {
    border-color: var(--danger);
  }
</style>
