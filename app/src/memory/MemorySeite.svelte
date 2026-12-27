<script lang="ts">
  // Einstieg fuer /memory: Leitung (#l=...) oder Mitspieler (#t=...). Ohne Zugangscode.
  import { tokenAusAdresse } from "../lib/bingo";
  import MemoryLeitung from "./MemoryLeitung.svelte";
  import MemorySpieler from "./MemorySpieler.svelte";

  const ziel = tokenAusAdresse();
  document.title = ziel?.art === "leitung" ? "Memory – Spielleitung" : "Memory";
</script>

<div class="rahmen">
  {#if ziel?.art === "leitung"}
    <MemoryLeitung token={ziel.token} />
  {:else if ziel?.art === "teilnahme"}
    <MemorySpieler token={ziel.token} />
  {:else}
    <main class="leer">
      <h1>Memory</h1>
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
