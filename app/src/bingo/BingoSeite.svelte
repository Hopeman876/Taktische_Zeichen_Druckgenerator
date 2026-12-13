<script lang="ts">
  // Einstieg fuer /bingo: Leitung (#l=...) oder Teilnehmer (#t=...). Ohne Zugangscode.
  import { tokenAusAdresse } from "../lib/bingo";
  import BingoLeitung from "./BingoLeitung.svelte";
  import BingoSpieler from "./BingoSpieler.svelte";

  const ziel = tokenAusAdresse();
  document.title = ziel?.art === "leitung" ? "Bingo – Spielleitung" : "Bingo";
</script>

<div class="rahmen">
  {#if ziel?.art === "leitung"}
    <BingoLeitung token={ziel.token} />
  {:else if ziel?.art === "teilnahme"}
    <BingoSpieler token={ziel.token} />
  {:else}
    <main class="leer">
      <h1>Bingo</h1>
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
