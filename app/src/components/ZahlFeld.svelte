<script lang="ts">
  // Zahlenfeld mit Grenzen, das nur gueltige Werte weitergibt. Beim Verlassen wird begrenzt.
  let {
    wert,
    min,
    max,
    ganz = false,
    nurFertig = false,
    setze,
  }: {
    wert: number;
    min: number;
    max: number;
    /** Nur ganze Zahlen. */
    ganz?: boolean;
    /** Erst beim Verlassen, mit Enter oder den Pfeilen uebernehmen, nicht bei jedem Tastendruck. */
    nurFertig?: boolean;
    setze: (wert: number) => void;
  } = $props();

  function eingabe(e: Event & { currentTarget: HTMLInputElement }, fertig: boolean): void {
    const feld = e.currentTarget;
    const x = ganz ? Math.round(feld.valueAsNumber) : feld.valueAsNumber;
    if (x >= min && x <= max) {
      if (x !== wert && (fertig || !nurFertig)) setze(x);
      if (fertig) feld.value = String(x);
    } else if (fertig) {
      const begrenzt = Number.isFinite(x) ? Math.min(max, Math.max(min, x)) : wert;
      if (begrenzt !== wert) setze(begrenzt);
      feld.value = String(begrenzt);
    }
  }
</script>

<input
  type="number"
  inputmode={ganz ? "numeric" : "decimal"}
  value={wert}
  {min}
  {max}
  step={ganz ? 1 : 0.5}
  oninput={(e) => eingabe(e, false)}
  onchange={(e) => eingabe(e, true)}
/>

<style>
  input {
    width: 100% !important;
  }
  @media (max-width: 760px) {
    input {
      font-size: 16px;
      min-height: 40px;
    }
  }
</style>
