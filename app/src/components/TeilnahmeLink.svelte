<script lang="ts">
  // Teilnahme-Link mit QR-Code auf den Leitungsseiten der Online-Spiele. Bis zur ersten Runde
  // aufgeklappt, danach eingeklappt (mehr Platz fuers Spiel); eine eigene Wahl der Leitung gilt weiter.
  import { istLokal, kopieren } from "../lib/bingo";

  let {
    link,
    qr,
    aufgeklappt,
  }: {
    link: string;
    /** QR-Code als SVG (`null`, solange er laedt). */
    qr: string | null;
    /** Vorgabe, solange die Leitung nicht selbst auf- oder zugeklappt hat. */
    aufgeklappt: boolean;
  } = $props();

  /** Anzeigedauer von „Kopiert ✓“. */
  const KOPIERT_MS = 2000;

  let gewaehlt = $state<boolean | null>(null);
  let kopiert = $state(false);
  let fehler = $state(false);
  const offen = $derived(gewaehlt ?? aufgeklappt);

  async function linkKopieren(): Promise<void> {
    fehler = !(await kopieren(link));
    if (fehler) {
      // Zum Markieren muss der Link zu sehen sein
      gewaehlt = true;
      return;
    }
    kopiert = true;
    setTimeout(() => (kopiert = false), KOPIERT_MS);
  }
</script>

<div class="kopf">
  <h2>Teilnahme-Link</h2>
  <button aria-expanded={offen} onclick={() => (gewaehlt = !offen)}>{offen ? "Einklappen" : "QR-Code zeigen"}</button>
</div>
{#if offen}
  {#if qr}<div class="qr" aria-label="QR-Code des Teilnahme-Links">{@html qr}</div>{/if}
  <textarea class="link" readonly rows="3" value={link} aria-label="Teilnahme-Link" onfocus={(e) => e.currentTarget.select()}></textarea>
{/if}
<button onclick={linkKopieren}>{kopiert ? "Kopiert ✓" : "Link kopieren"}</button>
{#if fehler}<p class="hinweis fehler">Kopieren nicht möglich – bitte den Link markieren und kopieren.</p>{/if}
{#if offen && istLokal(link)}
  <p class="hinweis">
    Der Link enthält eine Adresse aus dem lokalen Netz und funktioniert nur im selben WLAN. Für Teilnehmer
    von außen in der Konfiguration <code>APP_URL</code> auf die öffentliche Adresse setzen.
  </p>
{/if}

<style>
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  h2 {
    margin: 0;
    font-size: 16px;
  }
  .qr :global(svg) {
    width: 100%;
    max-width: 300px;
    height: auto;
    display: block;
    margin: 0 auto;
  }
  .link {
    width: 100%;
    resize: none;
    border: 1px solid var(--border);
    font-family: ui-monospace, monospace;
    overflow-wrap: anywhere;
    font-size: 12px;
    background: var(--panel-2);
    padding: 6px;
    border-radius: var(--radius);
  }
  .hinweis {
    margin: 0;
    white-space: normal;
  }
</style>
