<script lang="ts">
  // Kleine Marke „S1“ oder „S2“ fuer Projekte und Zeichen.
  import type { Layout } from "../lib/types";

  let { layout }: { layout: Layout } = $props();
</script>

<b class:s1={layout === "s1"} title={layout === "s1" ? "Doppelschild, braucht zwei Zellen" : "Einzelschild"}>
  {layout.toUpperCase()}
</b>

<style>
  b {
    display: inline-block;
    flex: none;
    font-size: 12px;
    line-height: 1.35;
    border-radius: 4px;
    padding: 0 5px;
    background: light-dark(#dfe5ec, #3a4552);
    color: var(--text);
  }
  .s1 {
    background: #5b2a86;
    color: #fff;
  }
</style>
