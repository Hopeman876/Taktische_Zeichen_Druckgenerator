<script lang="ts">
  // Ausklappbare Historie: je Team eine Spalte mit den gewaehlten Zeichen (Miniatur, Lage,
  // Treffer/Abgewehrt). Ein Klick auf die Miniatur zeigt das Zeichen gross (Nachbesprechung).
  import { gewaehltVon, TEAM_FARBEN, TEAMS, type SchussZeile } from "../lib/schiffe";

  let {
    schuesse,
    teams,
    bilder,
    offen = false,
  }: {
    schuesse: SchussZeile[];
    teams: readonly { name: string }[];
    bilder: Record<number, string>;
    /** Anfangs aufgeklappt (Tour). */
    offen?: boolean;
  } = $props();

  let gross = $state<SchussZeile | null>(null);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && gross && (gross = null)} />

<details class="historie" open={offen} data-tour="schiffe-historie">
  <summary>Historie ({schuesse.length})</summary>
  <div class="spalten">
    {#each TEAMS as team (team)}
      {@const liste = schuesse.filter((s) => s.team === team)}
      <div class="spalte">
        <h3 style:color={TEAM_FARBEN[team]}>{teams[team]?.name}</h3>
        {#if liste.length === 0}
          <p class="muted">Noch nichts gewählt.</p>
        {:else}
          <ol>
            {#each liste as s (s.id)}
              <li>
                <button class="mini" onclick={() => (gross = s)} title="Zeichen groß anzeigen" aria-label="Zeichen von {s.lage} groß anzeigen">
                  {#if bilder[s.zeichen]}<img src={bilder[s.zeichen]} alt="" />{/if}
                </button>
                <span class="lage">{s.lage}</span>
                <span class="ergebnis" class:treffer={s.treffer}>{s.treffer ? "Treffer" : "Abgewehrt"}</span>
                <span class="von muted">von {gewaehltVon(s)}</span>
                {#if s.name}<span class="name muted">{s.name}</span>{/if}
              </li>
            {/each}
          </ol>
        {/if}
      </div>
    {/each}
  </div>
</details>

{#if gross}
  <div class="overlay" role="dialog" aria-modal="true" aria-label="Zeichen {gross.lage}" tabindex="-1" onclick={(e) => e.target === e.currentTarget && (gross = null)} onkeydown={() => {}}>
    <div class="fenster">
      <h2>{gross.lage} · {gross.treffer ? "Treffer" : "Abgewehrt"}</h2>
      <p class="muted gross-von">gewählt von {gewaehltVon(gross)}</p>
      {#if bilder[gross.zeichen]}<img src={bilder[gross.zeichen]} alt={gross.name ?? ""} />{/if}
      {#if gross.name}<p class="gross-name">{gross.name}</p>{/if}
      <!-- svelte-ignore a11y_autofocus -->
      <button class="primary" onclick={() => (gross = null)} autofocus>Schließen</button>
    </div>
  </div>
{/if}

<style>
  .historie {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px 14px;
  }
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  .spalten {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    margin-top: 10px;
  }
  h3 {
    margin: 0 0 6px;
    font-size: 14px;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding-bottom: 4px;
    border-bottom: 1px solid var(--border);
  }
  .mini {
    width: 44px;
    height: 44px;
    padding: 2px;
    background: #fff;
    flex: none;
  }
  .mini img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .lage {
    font-weight: 700;
    min-width: 2.5em;
  }
  .ergebnis {
    color: var(--ok);
    font-weight: 600;
  }
  .ergebnis.treffer {
    color: var(--danger);
  }
  .von {
    font-size: 12px;
  }
  .gross-von {
    margin: -6px 0 0;
  }
  .name {
    flex-basis: 100%;
    font-size: 12px;
  }
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(10, 16, 24, 0.6);
    display: grid;
    place-items: center;
    padding: 12px;
  }
  .fenster {
    background: var(--panel);
    border-radius: 12px;
    padding: 20px;
    width: min(520px, 100%);
    max-height: calc(100dvh - 24px);
    overflow: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }
  .fenster h2 {
    margin: 0;
    font-size: 18px;
  }
  .fenster img {
    width: min(360px, 80vw, 100dvh - 230px);
    height: min(360px, 80vw, 100dvh - 230px);
    object-fit: contain;
    background: #fff;
    border-radius: 8px;
  }
  .gross-name {
    margin: 0;
    font-size: 22px;
    font-weight: 700;
    text-align: center;
  }
  @media (max-width: 480px) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
