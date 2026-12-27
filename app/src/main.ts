import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import BingoSeite from "./bingo/BingoSeite.svelte";
import MemorySeite from "./memory/MemorySeite.svelte";
import SchiffeSeite from "./schiffe/SchiffeSeite.svelte";
import { istWeb } from "./lib/api";

// Das Standard-Kontextmenue des WebViews (Edge: "Teilen", "Weitere Tools" ...) gehoert nicht in
// die App. In Eingabefeldern bleibt es fuer Ausschneiden/Kopieren/Einfuegen erhalten.
// Im Browser bleibt das gewohnte Kontextmenue erhalten.
if (!istWeb) {
  document.addEventListener("contextmenu", (e) => {
    const ziel = e.target as HTMLElement | null;
    const eingabe = ziel?.closest("input, textarea, [contenteditable='true']");
    if (!eingabe) e.preventDefault();
  });
}

// Online-Bingo (/bingo), Online-Schiffe-versenken (/schiffe) und Online-Memory (/memory) brauchen
// keinen Zugangscode und laden die Druckgenerator-Oberflaeche nicht.
const pfad = istWeb ? location.pathname.replace(/\/+$/, "") : "";
const ONLINE_SEITEN = { "/bingo": BingoSeite, "/schiffe": SchiffeSeite, "/memory": MemorySeite };
const seite = pfad in ONLINE_SEITEN ? ONLINE_SEITEN[pfad as keyof typeof ONLINE_SEITEN] : App;
const app = mount(seite, { target: document.getElementById("app")! });

export default app;
