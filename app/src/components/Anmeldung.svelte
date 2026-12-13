<script lang="ts">
  // Anmeldung im Browser mit dem gemeinsamen Zugangscode (keine Benutzerkonten).
  import { fehlerText, zugang } from "../lib/api";

  let { appName, angemeldet }: { appName: string; angemeldet: () => void } = $props();

  let code = $state("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  async function absenden(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (laeuft || code.trim() === "") return;
    laeuft = true;
    fehler = null;
    try {
      await zugang.anmelden(code);
      code = "";
      angemeldet();
    } catch (err) {
      fehler = fehlerText(err);
    } finally {
      laeuft = false;
    }
  }
</script>

<main class="anmeldung">
  <form class="karte" onsubmit={absenden}>
    <h1>{appName}</h1>
    <p class="muted">Bitte den Zugangscode eingeben.</p>
    <!-- Benutzername fuer Passwortmanager (es gibt nur den gemeinsamen Zugang) -->
    <input type="text" name="username" autocomplete="username" value="zugang" hidden readonly />
    <label for="zugangscode">Zugangscode</label>
    <input
      id="zugangscode"
      name="password"
      type="password"
      autocomplete="current-password"
      autocapitalize="none"
      spellcheck="false"
      bind:value={code}
      disabled={laeuft}
    />
    {#if fehler}<div class="hinweis fehler" role="alert">{fehler}</div>{/if}
    <button class="primary" type="submit" disabled={laeuft || code.trim() === ""}>
      {laeuft ? "Prüfe …" : "Anmelden"}
    </button>
  </form>
</main>

<style>
  .anmeldung {
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 16px;
    background: var(--bg);
  }
  .karte {
    width: min(380px, 100%);
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 24px;
    background: var(--panel);
    border-radius: 10px;
    box-shadow: var(--shadow);
  }
  h1 {
    margin: 0;
    font-size: 20px;
  }
  p {
    margin: 0;
  }
  input {
    font-size: 16px;
  }
</style>
