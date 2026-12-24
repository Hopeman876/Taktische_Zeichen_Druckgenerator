<script lang="ts">
  // Einstellungen rechts neben dem Blatt (am Telefon in einem Dialog): gewaehlte Zelle und Blatt.
  import { fehlerText } from "../lib/api";
  import { dateienWaehlen } from "../lib/plattform";
  import { logoLesen, LOGO_ACCEPT } from "../lib/uebersichtLogo";
  import { uebersicht } from "../lib/uebersicht.svelte";
  import { darstellungVon, geometrie } from "../lib/uebersicht";
  import { gruppenTitel } from "../lib/uebersichtListe";
  import type { BlattFormat, Darstellung } from "../lib/types";
  import LayoutMarke from "./LayoutMarke.svelte";
  import UebersichtBild from "./UebersichtBild.svelte";
  import ZahlFeld from "./ZahlFeld.svelte";

  let { teil = "beide", schriften }: { teil?: "beide" | "zelle" | "blatt"; schriften: string[] } = $props();

  /** Schrift, unter der „wie exportiert“ kaum noch lesbar ist (pt). */
  const LESBAR_PT = 6;

  const info = $derived(uebersicht.info);
  const u = $derived(uebersicht.stand);
  const k = $derived(uebersicht.koffer);
  const i = $derived(uebersicht.index);
  const gewaehlt = $derived(uebersicht.gewaehlt);
  const eine = $derived(gewaehlt.length === 1 ? gewaehlt[0] : null);
  const eintrag = $derived(eine?.zeichen ? uebersicht.eintraege.get(eine.zeichen) : undefined);
  const fehlt = $derived(uebersicht.fehlt(eine?.zeichen ?? null));
  const geo = $derived(geometrie(k, info));
  const komma = (x: number) => x.toFixed(1).replace(".", ",");

  /** Dateiname und Pfad der Grafik: gefunden oder gesucht. */
  const pfad = $derived.by(() => {
    if (!eintrag) return "";
    const v = eintrag.zeichen.vorlage;
    if (v.art === "blanko") return "Blanko-Zeichen ohne Grafik";
    return uebersicht.status.get(eintrag.zeichen.id)?.pfad ?? v.pfad;
  });

  /** Kleinste Schriftgroesse, auf die ein „wie exportiert“ gezeigtes Schild schrumpft. */
  const exportiertPt = $derived.by(() => {
    let kleinste = Infinity;
    for (const z of k.zellen) {
      const e = z.zeichen ? uebersicht.eintraege.get(z.zeichen) : undefined;
      if (!e || darstellungVon(k, z, e.projekt.config.layout) !== "exportiert") continue;
      const c = e.projekt.config;
      const g = c.layout === "s1" ? c.s1.groesse : c.s2;
      const s = Math.min((z.spalten * geo.zelleB) / g.breite_mm, (z.zeilen * geo.zelleH) / g.hoehe_mm);
      kleinste = Math.min(kleinste, c.text.font_size_pt * s);
    }
    return kleinste;
  });

  async function logoWaehlen(): Promise<void> {
    const [datei] = await dateienWaehlen(LOGO_ACCEPT, false);
    if (!datei) return;
    try {
      const logo = await logoLesen(datei);
      uebersicht.aendern("Logo gewählt", (s) => void (s.logo = logo));
    } catch (e) {
      uebersicht.melden(fehlerText(e));
    }
  }
</script>

{#snippet darstellungen()}
  <option value="grafik">nur Grafik</option>
  <option value="exportiert">wie exportiert</option>
  <option value="dateiname">Dateiname</option>
{/snippet}

{#if teil !== "blatt" && uebersicht.auswahl.size > 0}
  {#if eintrag}
    <div class="karte" class:fehlt>
      {#if fehlt}
        <strong class="rot">{info.grafik_fehlt}</strong>
      {:else}
        <div class="gross">
          <UebersichtBild
            {eintrag}
            darstellung={eintrag.projekt.config.layout === "s1" ? "exportiert" : "grafik"}
            px={280}
            sofort
          />
        </div>
      {/if}
      <div>
        <div class="muted klein">{fehlt ? "Gesuchte Datei" : "Grafik"}</div>
        <div class="grafikname">{eintrag.zeichen.name}</div>
        <div class="klein">{pfad}</div>
      </div>
      <div class="klein"><LayoutMarke layout={eintrag.projekt.config.layout} /> {gruppenTitel(eintrag.projekt)}</div>
    </div>
  {:else if gewaehlt.length > 1}
    <div class="karte">
      <div class="grafikname">{gewaehlt.length} Zellen ausgewählt</div>
      <div class="klein">{gewaehlt.map((z) => uebersicht.nameVon(z)).join(", ")}</div>
    </div>
  {/if}

  <div class="block" data-tour="uebersicht-zelle">
    {#if gewaehlt.length === 0}
      <h2>{uebersicht.auswahl.size > 1 ? `${uebersicht.auswahl.size} leere Zellen` : "Leere Zelle"}</h2>
    {/if}
    {#if gewaehlt.some((z) => z.zeichen)}
      <label class="feld">
        <span>Darstellung</span>
        <select
          value={gewaehlt[0].darstellung ?? ""}
          onchange={(e) => uebersicht.zelleAendern("darstellung", (e.currentTarget.value || null) as Darstellung | null)}
        >
          <option value="">wie Blatt</option>
          {@render darstellungen()}
        </select>
      </label>
    {/if}
    {#if gewaehlt.length <= 1}
      <label class="spalte">
        <span>{eintrag ? "Beschriftung unter dem Zeichen" : "Freier Text"}</span>
        <textarea rows="2" value={eine?.text ?? ""} oninput={(e) => uebersicht.zelleAendern("text", e.currentTarget.value)}
        ></textarea>
      </label>
    {/if}
    {#if gewaehlt.length > 0}
      {@const z = gewaehlt[0]}
      <label class="feld">
        <span>Schrift</span>
        <select
          value={z.schrift ?? ""}
          onchange={(e) => uebersicht.zelleAendern("schrift", e.currentTarget.value || null)}
        >
          <option value="">wie Überschrift</option>
          {#each schriften as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </label>
      <label class="feld">
        <span>Schriftgröße (pt)</span>
        <ZahlFeld wert={z.schrift_pt} min={info.schrift_pt[0]} max={info.schrift_pt[1]} setze={(x) => uebersicht.zelleAendern("schrift_pt", x)} />
      </label>
      <label class="feld">
        <span>Farbe</span>
        <input type="color" value={z.farbe} oninput={(e) => uebersicht.zelleAendern("farbe", e.currentTarget.value)} />
      </label>
      <label class="haken">
        <input type="checkbox" checked={z.fett} onchange={(e) => uebersicht.zelleAendern("fett", e.currentTarget.checked)} />
        Fett
      </label>
    {/if}
  </div>
{/if}

{#if teil !== "zelle"}
  <div class="block" data-tour="uebersicht-einstellungen">
    <h2>Blatt für {u.bezeichnung} {i + 1}</h2>
    <label class="spalte">
      <span>Überschrift</span>
      <input
        type="text"
        value={k.ueberschrift}
        oninput={(e) => uebersicht.blattAendern({ ueberschrift: e.currentTarget.value }, "ueberschrift")}
      />
    </label>
    <label class="feld">
      <span>Schriftgröße (pt)</span>
      <ZahlFeld wert={k.ueberschrift_pt} min={info.schrift_pt[0]} max={info.schrift_pt[1]} setze={(x) => uebersicht.blattAendern({ ueberschrift_pt: x }, "titelpt")} />
    </label>
    <label class="feld">
      <span>Farbe</span>
      <input
        type="color"
        value={k.ueberschrift_farbe}
        oninput={(e) => uebersicht.blattAendern({ ueberschrift_farbe: e.currentTarget.value }, "titelfarbe")}
      />
    </label>
    <label class="spalte">
      <span>Nummer (leer = automatisch)</span>
      <input
        type="text"
        value={k.nummer}
        placeholder={uebersicht.automatischeNummer(i)}
        oninput={(e) => uebersicht.blattAendern({ nummer: e.currentTarget.value }, "nummer")}
      />
    </label>
    <label class="haken">
      <input
        type="checkbox"
        checked={k.nummer_zeigen}
        onchange={(e) => uebersicht.blattAendern({ nummer_zeigen: e.currentTarget.checked })}
      />
      Nummer auf diesem Blatt zeigen
    </label>
    <label class="feld">
      <span>Format</span>
      <select value={k.format} onchange={(e) => uebersicht.blattAendern({ format: e.currentTarget.value as BlattFormat })}>
        {#each info.formate as f (f.format)}<option value={f.format}>DIN {f.format.toUpperCase()}</option>{/each}
      </select>
    </label>
    <label class="feld">
      <span>Ausrichtung</span>
      <select
        value={k.querformat ? "quer" : "hoch"}
        onchange={(e) => uebersicht.blattAendern({ querformat: e.currentTarget.value === "quer" })}
      >
        <option value="quer">Querformat</option>
        <option value="hoch">Hochformat</option>
      </select>
    </label>
    <label class="feld">
      <span>Spalten</span>
      <ZahlFeld wert={k.spalten} min={1} max={info.max_spalten} ganz nurFertig setze={(x) => uebersicht.blattAendern({ spalten: x }, "spalten")} />
    </label>
    <label class="feld">
      <span>Zeilen</span>
      <ZahlFeld wert={k.zeilen} min={1} max={info.max_zeilen} ganz nurFertig setze={(x) => uebersicht.blattAendern({ zeilen: x }, "zeilen")} />
    </label>
    {#each [["darstellung", "S2-Zeichen"], ["darstellung_s1", "S1-Doppelzeichen"]] as const as [feld, label] (feld)}
      <label class="feld">
        <span>{label}</span>
        <select value={k[feld]} onchange={(e) => uebersicht.blattAendern({ [feld]: e.currentTarget.value as Darstellung })}>
          {@render darstellungen()}
        </select>
      </label>
    {/each}
    <div class="muted klein">Eine Zelle ist {komma(geo.zelleB)} × {komma(geo.zelleH)} mm groß.</div>
    {#if exportiertPt < LESBAR_PT}
      <div class="hinweis info">
        „Wie exportiert“ ist hier verkleinert. Die Schrift auf den Schildern wird etwa {komma(exportiertPt)} pt groß.
      </div>
    {/if}
    {#if u.koffer.length > 1}
      <button onclick={() => uebersicht.fuerAlle()}>Format und Raster für alle übernehmen</button>
    {/if}
  </div>

  <div class="block">
    <h2>Für alle Blätter</h2>
    <label class="feld">
      <span>Bezeichnung</span>
      <select
        value={u.bezeichnung}
        onchange={(e) => {
          const wert = e.currentTarget.value;
          uebersicht.aendern("Bezeichnung geändert", (s) => void (s.bezeichnung = wert));
        }}
      >
        {#each [...new Set(["Koffer", "Box", u.bezeichnung])] as b (b)}<option value={b}>{b}</option>{/each}
      </select>
    </label>
    <label class="feld">
      <span>Schrift</span>
      <select
        value={u.schrift}
        onchange={(e) => {
          const wert = e.currentTarget.value;
          uebersicht.aendern("Schrift geändert", (s) => void (s.schrift = wert));
        }}
      >
        {#each [...new Set([u.schrift, ...schriften])] as s (s)}<option value={s}>{s}</option>{/each}
      </select>
    </label>
    <label class="spalte">
      <span>Eigentümer</span>
      <input
        type="text"
        value={u.eigentuemer}
        placeholder="z. B. Ortsverband Musterstadt"
        oninput={(e) => {
          const wert = e.currentTarget.value;
          uebersicht.aendern("Eigentümer geändert", (s) => void (s.eigentuemer = wert), "eigentuemer");
        }}
      />
    </label>
    <div class="reihe">
      <span class="breit">Logo</span>
      {#if u.logo}<img src={u.logo} alt="Gewähltes Logo" />{/if}
      <button onclick={logoWaehlen}>{u.logo ? "Ändern…" : "Wählen…"}</button>
      {#if u.logo}
        <button onclick={() => uebersicht.aendern("Logo entfernt", (s) => void (s.logo = null))}>Entfernen</button>
      {/if}
    </div>
    <label class="haken">
      <input
        type="checkbox"
        checked={k.eigentuemer_zeigen}
        onchange={(e) => uebersicht.blattAendern({ eigentuemer_zeigen: e.currentTarget.checked })}
      />
      Eigentümer auf diesem Blatt zeigen
    </label>
    <label class="haken">
      <input type="checkbox" checked={k.logo_zeigen} onchange={(e) => uebersicht.blattAendern({ logo_zeigen: e.currentTarget.checked })} />
      Logo auf diesem Blatt zeigen
    </label>
  </div>
{/if}

<style>
  .karte {
    display: grid;
    gap: 8px;
    padding: 12px;
    background: var(--accent-soft);
    border-bottom: 1px solid var(--border);
  }
  .karte.fehlt {
    background: var(--danger-soft);
  }
  .gross {
    height: 110px;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 6px;
  }
  .grafikname {
    font-size: 20px;
    font-weight: 700;
    line-height: 1.2;
    overflow-wrap: anywhere;
  }
  .klein {
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .rot {
    color: var(--danger);
  }
  .block {
    padding: 12px;
    border-bottom: 1px solid var(--border);
    display: grid;
    gap: 8px;
  }
  .feld {
    padding: 0;
    grid-template-columns: minmax(0, 1fr) 140px;
  }
  .feld select {
    width: 100%;
  }
  .spalte {
    display: grid;
    gap: 3px;
  }
  textarea {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 5px 7px;
    resize: vertical;
    min-width: 0;
  }
  .haken,
  .reihe {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .breit {
    flex: 1;
  }
  .reihe img {
    max-width: 56px;
    max-height: 32px;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 2px;
  }
  input[type="color"] {
    width: 48px;
    height: 30px;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel);
  }
  .hinweis.info {
    background: var(--accent-soft);
    color: var(--text);
  }
  @media (max-width: 760px) {
    /* Ab 16 px zoomt das Telefon beim Antippen nicht in die Seite */
    textarea,
    select,
    input[type="text"] {
      font-size: 16px;
      min-height: 40px;
    }
  }
</style>
