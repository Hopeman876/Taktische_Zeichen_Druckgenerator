<script lang="ts">
  // Einstieg fuer /schiffe: Leitung (#l=...) oder Team (#t=...). Ohne Zugangscode.
  import { tokenAusAdresse } from "../lib/bingo";
  import SchiffeLeitung from "./SchiffeLeitung.svelte";
  import SchiffeTeam from "./SchiffeTeam.svelte";

  const ziel = tokenAusAdresse();
  document.title = ziel?.art === "leitung" ? "Schiffe versenken – Spielleitung" : "Schiffe versenken";
</script>

<div class="rahmen">
  {#if ziel?.art === "leitung"}
    <SchiffeLeitung token={ziel.token} />
  {:else if ziel?.art === "teilnahme"}
    <SchiffeTeam token={ziel.token} />
  {:else}
    <main class="leer">
      <h1>Schiffe versenken</h1>
      <p>Dieser Link ist unvollständig. Bitte den Link oder QR-Code der Spielleitung verwenden.</p>
    </main>
  {/if}
</div>

<style>
  /* Seite scrollt selbst (html/body haben feste Hoehe fuer die Druckgenerator-Oberflaeche) */
  .rahmen {
    height: 100%;
    overflow: auto;
  }
  .leer {
    max-width: 480px;
    margin: 40px auto;
    padding: 0 16px;
  }
</style>
