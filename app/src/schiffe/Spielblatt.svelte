<script lang="ts">
  // Gemeinsames Blatt fuer Leitung und Teams: Raster mit Spalten (A, B, …) und Zeilen (1, 2, …).
  // Gewaehlte Felder zeigen, welches Team getroffen hat oder wer abgewehrt hat.
  import { anderes, gewaehltVon, spaltenname, TEAM_FARBEN, TEAMS, type RundeZeile, type SchussZeile, type Team } from "../lib/schiffe";

  /** Team, das den Punkt fuer ein entschiedenes Feld bekommt. */
  function punktFuer(s: SchussZeile): Team {
    return s.treffer === false ? anderes(s.team) : s.team;
  }

  let {
    runde,
    bilder,
    teams,
    waehlbar,
    waehlen,
  }: {
    runde: RundeZeile;
    /** Teamnamen fuer Feldtext und Legende. */
    teams: readonly { name: string }[];
    /** Bild je Zeichen-Nummer. */
    bilder: Record<number, string>;
    /** Freie Felder lassen sich anklicken. */
    waehlbar: boolean;
    waehlen: (feld: number) => void;
  } = $props();

  const gewaehlt = $derived(
    new Map<number, SchussZeile>([...runde.schuesse, ...(runde.offen ? [runde.offen] : [])].map((s) => [s.feld, s])),
  );
  const spalten = $derived([...Array(runde.spalten).keys()]);
  const zeilen = $derived([...Array(runde.zeilen).keys()]);
</script>

<div class="platz">
  <div class="blatt" style:--spalten={runde.spalten} style:--zeilen={runde.zeilen}>
    <span class="ecke"></span>
    {#each spalten as s (s)}<span class="kopf">{spaltenname(s)}</span>{/each}
    {#each zeilen as z (z)}
      <span class="kopf zeile">{z + 1}</span>
      {#each spalten as s (s)}
        {@const feld = z * runde.spalten + s}
        {@const schuss = gewaehlt.get(feld)}
        {@const zeichen = runde.felder[feld]}
        {@const lage = `${spaltenname(s)}${z + 1}`}
        {#if schuss && schuss.treffer === null}
          <div class="feld offen" title="{lage}: gewählt von {gewaehltVon(schuss)}">
            {#if bilder[zeichen]}<img src={bilder[zeichen]} alt="" />{/if}
          </div>
        {:else if schuss}
          {@const team = punktFuer(schuss)}
          {@const art = schuss.treffer ? "Treffer" : "Abgewehrt"}
          <div class="feld entschieden" style:--farbe={TEAM_FARBEN[team]} title="{lage}: {art} – Punkt für {teams[team]?.name} (gewählt von {gewaehltVon(schuss)})">
            <svg class="symbol" viewBox="0 0 100 100" aria-hidden="true">
              {#if schuss.treffer}
                <path
                  d="M50 2l9 25 24-14-9 25 26 2-22 14 18 19-26-4 2 26-17-20-17 20 2-26-26 4 18-19L-2 40l26-2-9-25 24 14z"
                />
              {:else}
                <path d="M50 4l40 14v26c0 26-17 44-40 52C27 88 10 70 10 44V18z" />
              {/if}
            </svg>
            <span class="nummer" aria-hidden="true">{team + 1}</span>
            <span class="text"><strong>{art}</strong><span class="teamname">{teams[team]?.name}</span></span>
            <span class="sr-only">{lage}: {art}, Punkt für {teams[team]?.name}</span>
          </div>
        {:else}
          <button class="feld frei" disabled={!waehlbar} onclick={() => waehlen(feld)} aria-label="Feld {lage}">
            {#if bilder[zeichen]}<img src={bilder[zeichen]} alt="" />{/if}
          </button>
        {/if}
      {/each}
    {/each}
  </div>
</div>
<p class="legende">
  {#each TEAMS as t (t)}<span><span class="probe" style:background={TEAM_FARBEN[t]}></span>Punkt für {teams[t]?.name}</span>{/each}
  <span class="muted">Stern = Treffer · Schild = abgewehrt (richtig benannt)</span>
</p>

<style>
  .platz {
    container-type: inline-size;
  }
  /* `--blatt-rest` setzt die Seite: so viel Hoehe des Fensters brauchen alle anderen Teile */
  .blatt {
    --luecke: 3px;
    --kopf-breite: 24px;
    --kopf-hoehe: 22px;
    --feld: max(
      22px,
      min(
        (100cqw - var(--kopf-breite) - (var(--spalten) + 2) * var(--luecke)) / var(--spalten),
        (100dvh - var(--blatt-rest, 300px) - var(--kopf-hoehe) - (var(--zeilen) + 2) * var(--luecke)) / var(--zeilen)
      )
    );
    display: grid;
    grid-template-columns: var(--kopf-breite) repeat(var(--spalten), var(--feld));
    grid-template-rows: var(--kopf-hoehe) repeat(var(--zeilen), var(--feld));
    gap: var(--luecke);
    background: var(--accent);
    padding: var(--luecke);
    border-radius: 8px;
    width: fit-content;
    margin: 0 auto;
  }
  .ecke,
  .kopf {
    color: var(--accent-text);
    font-weight: 700;
    font-size: 13px;
    display: grid;
    place-items: center;
  }
  .feld {
    min-width: 0;
    background: #fff;
    border: none;
    border-radius: 3px;
    padding: 0;
    position: relative;
    overflow: hidden;
  }
  /* Bild absolut einpassen: hohe Grafiken duerfen die Zeile nicht strecken */
  .feld img {
    position: absolute;
    inset: 6%;
    width: 88%;
    height: 88%;
    object-fit: contain;
  }
  .frei:disabled {
    cursor: default;
    opacity: 1;
  }
  .frei:not(:disabled):hover {
    outline: 3px solid var(--aktuell);
    outline-offset: -3px;
  }
  /* Gerade gewaehlt: dick gelb wie die aufgedeckten Karten im Memory */
  .offen {
    container-type: inline-size;
    animation: blinken 1s ease-in-out infinite alternate;
  }
  .offen::after {
    content: "";
    position: absolute;
    inset: 0;
    border: clamp(4px, 9cqw, 14px) solid var(--aktuell);
    border-radius: inherit;
    box-shadow: inset 0 0 0 1px var(--aktuell-kante);
  }
  .offen img {
    inset: 13%;
    width: 74%;
    height: 74%;
  }
  @keyframes blinken {
    from {
      background: #fff;
    }
    to {
      background: color-mix(in srgb, var(--aktuell) 35%, #fff);
    }
  }
  /* Entschiedenes Feld: ganz in der Farbe des Teams, das den Punkt bekommt */
  .entschieden {
    background: var(--farbe);
    color: #fff;
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .symbol {
    width: 52%;
    height: 52%;
    fill: #fff;
  }
  .nummer {
    position: absolute;
    top: 2px;
    right: 4px;
    font-size: 12px;
    font-weight: 800;
    line-height: 1;
  }
  .text {
    display: none;
    flex-direction: column;
    align-items: center;
    font-size: 12px;
    line-height: 1.15;
    max-width: 94%;
    text-align: center;
  }
  .teamname {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Genug Platz (Tablet, PC, Beamer): Symbol kleiner, dafuer Text statt Nummer */
  @container (min-width: 76px) {
    .symbol {
      width: 40%;
      height: 40%;
    }
    .text {
      display: flex;
    }
    .nummer {
      display: none;
    }
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    margin: 6px 0 0;
    font-size: 13px;
  }
  .legende > span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .probe {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    display: inline-block;
  }
  @media (prefers-reduced-motion: reduce) {
    .offen {
      animation: none;
      background: color-mix(in srgb, var(--aktuell) 35%, #fff);
    }
  }
</style>
