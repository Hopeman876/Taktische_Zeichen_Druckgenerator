<script lang="ts">
  // Seitliche Beschriftungen der Koffer: Masse, Texte und genaue Vorschau der DIN-A4-Seiten.
  import type { Beschriftung, LabelLayout } from "../lib/types";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import UebersichtSeiten from "./UebersichtSeiten.svelte";
  import ZahlFeld from "./ZahlFeld.svelte";

  /** Mehr passt nicht auf DIN A4 mit 10 mm Rand. */
  const MAX_BREITE_MM = 277;
  const MAX_HOEHE_MM = 277;
  const MAX_ABSTAND_MM = 30;

  const info = $derived(uebersicht.info);
  const u = $derived(uebersicht.stand);
  const b = $derived(u.beschriftung);

  function setze(aenderung: Partial<Beschriftung>, schluessel = ""): void {
    uebersicht.aendern("Beschriftung eingestellt", (s) => void Object.assign(s.beschriftung, aenderung), schluessel);
  }
</script>

<div class="beschriftungen">
  <section class="form">
    <div class="block" data-tour="uebersicht-beschriftung">
      <h2>Maße und Anzahl</h2>
      <label class="feld">
        <span>Breite (mm)</span>
        <ZahlFeld wert={b.breite_mm} min={info.min_beschriftung_mm[0]} max={MAX_BREITE_MM} setze={(x) => setze({ breite_mm: x }, "b.breite")} />
      </label>
      <label class="feld">
        <span>Höhe (mm)</span>
        <ZahlFeld wert={b.hoehe_mm} min={info.min_beschriftung_mm[1]} max={MAX_HOEHE_MM} setze={(x) => setze({ hoehe_mm: x }, "b.hoehe")} />
      </label>
      <label class="feld">
        <span>Stück je {u.bezeichnung}</span>
        <ZahlFeld wert={b.anzahl} min={1} max={info.max_beschriftungen} ganz setze={(x) => setze({ anzahl: x }, "b.anzahl")} />
      </label>
      <label class="feld">
        <span>Abstand (mm)</span>
        <ZahlFeld wert={b.abstand_mm} min={0} max={MAX_ABSTAND_MM} setze={(x) => setze({ abstand_mm: x }, "b.abstand")} />
      </label>
      <label class="feld">
        <span>Schriftgröße (pt)</span>
        <ZahlFeld wert={b.schrift_pt} min={info.schrift_pt[0]} max={info.schrift_pt[1]} setze={(x) => setze({ schrift_pt: x }, "b.schrift")} />
      </label>
      <label class="spalte">
        <span>Aufteilung</span>
        <select value={b.layout} onchange={(e) => setze({ layout: e.currentTarget.value as LabelLayout })}>
          <option value="logo_links">Logo links, Text links</option>
          <option value="zentriert">Logo links, Text zentriert</option>
          <option value="logo_rechts">Text links, Logo rechts</option>
        </select>
      </label>
      <label class="haken">
        <input type="checkbox" checked={b.nummer_zeigen} onchange={(e) => setze({ nummer_zeigen: e.currentTarget.checked })} />
        Nummer zeigen („{uebersicht.nummer(0)}“)
      </label>
      <label class="haken">
        <input type="checkbox" checked={b.eigentuemer_zeigen} onchange={(e) => setze({ eigentuemer_zeigen: e.currentTarget.checked })} />
        Eigentümer zeigen
      </label>
      <label class="haken">
        <input type="checkbox" checked={b.logo_zeigen} onchange={(e) => setze({ logo_zeigen: e.currentTarget.checked })} />
        Logo zeigen
      </label>
      {#if (b.eigentuemer_zeigen && !u.eigentuemer.trim()) || (b.logo_zeigen && !u.logo)}
        <div class="muted klein">Eigentümer und Logo gibst du bei den Blättern unter „Für alle Blätter“ an.</div>
      {/if}
    </div>
    <div class="block">
      <h2>Texte</h2>
      <div class="muted klein">Überschrift und Nummer gelten für das Übersichtsblatt und die Beschriftung.</div>
      {#each u.koffer as k, i (i)}
        <div class="koffer">
          <label class="spalte">
            <span>Überschrift</span>
            <input
              type="text"
              value={k.ueberschrift}
              oninput={(e) => uebersicht.blattAendern({ ueberschrift: e.currentTarget.value }, "ueberschrift", i)}
            />
          </label>
          <label class="spalte">
            <span>Nummer (leer = automatisch)</span>
            <input
              type="text"
              value={k.nummer}
              placeholder={uebersicht.automatischeNummer(i)}
              oninput={(e) => uebersicht.blattAendern({ nummer: e.currentTarget.value }, "nummer", i)}
            />
          </label>
        </div>
      {/each}
    </div>
  </section>
  <section class="vorschau" aria-label="Vorschau der Beschriftungen"><UebersichtSeiten teil="beschriftungen" /></section>
</div>

<style>
  .beschriftungen {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 330px minmax(0, 1fr);
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
  }
  .form {
    background: var(--panel);
    border-right: 1px solid var(--border);
    overflow: auto;
    min-height: 0;
  }
  .vorschau {
    padding: 12px;
    min-height: 0;
    background: light-dark(#dfe3e8, #0f1216);
  }
  .block {
    padding: 12px;
    border-bottom: 1px solid var(--border);
    display: grid;
    gap: 8px;
  }
  .feld {
    padding: 0;
    grid-template-columns: minmax(0, 1fr) 110px;
  }
  .spalte {
    display: grid;
    gap: 3px;
  }
  .haken {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .klein {
    font-size: 13px;
  }
  .koffer {
    display: grid;
    gap: 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 8px;
  }
  @media (max-width: 760px) {
    .beschriftungen {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: 42% minmax(0, 1fr);
    }
    .vorschau {
      order: -1;
      padding: 8px;
    }
    .form {
      border-right: 0;
      border-top: 1px solid var(--border);
    }
    input[type="text"] {
      font-size: 16px;
      min-height: 40px;
    }
  }
</style>
