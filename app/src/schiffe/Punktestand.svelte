<script lang="ts">
  // Punktestand beider Teams: Treffer der Runde (von Ziel), gewonnene Runden, wer am Zug ist.
  import { TEAM_FARBEN, TEAMS, type RundeZeile } from "../lib/schiffe";

  let {
    runde,
    teams,
    meinTeam = null,
  }: {
    runde: RundeZeile | null;
    teams: readonly { name: string; siege: number }[];
    meinTeam?: number | null;
  } = $props();
</script>

<div class="stand">
  {#each TEAMS as team (team)}
    <div
      class="team"
      class:am-zug={runde?.laeuft && runde.am_zug === team}
      class:sieger={runde?.ende?.art === "sieg" && runde.ende.team === team}
      style:--farbe={TEAM_FARBEN[team]}
    >
      <span class="name">{teams[team]?.name}{meinTeam === team ? " (ihr)" : ""}</span>
      {#if runde}
        <span class="treffer" title="Treffer in dieser Runde">{runde.treffer[team]} / {runde.ziel}</span>
        <!-- Unsichtbar statt weggelassen, damit der Punktestand am Rundenende nicht schrumpft -->
        <span class="zug" class:unsichtbar={!runde.laeuft || runde.am_zug !== team}>am Zug</span>
      {/if}
      <span class="siege muted" title="Gewonnene Runden">{teams[team]?.siege ?? 0} {teams[team]?.siege === 1 ? "Runde" : "Runden"} gewonnen</span>
    </div>
  {/each}
</div>

<style>
  .stand {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .team {
    border: 2px solid var(--border);
    border-left: 8px solid var(--farbe);
    border-radius: 8px;
    padding: 5px 10px;
    background: var(--panel);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 12px;
    min-width: 0;
  }
  .team.am-zug {
    border-color: var(--farbe);
    box-shadow: 0 0 0 2px var(--farbe) inset;
  }
  .team.sieger {
    border-color: var(--ok);
    background: color-mix(in srgb, var(--ok) 12%, var(--panel));
  }
  .name {
    font-weight: 700;
    color: var(--farbe);
    overflow-wrap: anywhere;
    flex: 1 1 100%;
  }
  .treffer {
    font-size: 22px;
    line-height: 1.25;
    font-weight: 800;
  }
  .siege {
    font-size: 12px;
  }
  .unsichtbar {
    visibility: hidden;
  }
  .zug {
    font-size: 12px;
    font-weight: 700;
    color: #fff;
    background: var(--farbe);
    border-radius: 10px;
    padding: 1px 8px;
  }
  /* Genug Platz: alles in einer Zeile, damit mehr Hoehe fuer das Blatt bleibt */
  @media (min-width: 700px) {
    .name {
      flex: 0 1 auto;
    }
    .siege {
      margin-left: auto;
    }
  }
</style>
