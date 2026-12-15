import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import BingoSeite from "./bingo/BingoSeite.svelte";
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

// Online-Bingo (/bingo, falls ONLINE_BINGO an) braucht keinen Zugangscode und laedt die
// Druckgenerator-Oberflaeche nicht.
const istBingo = istWeb && location.pathname.replace(/\/+$/, "") === "/bingo";
const app = mount(istBingo ? BingoSeite : App, { target: document.getElementById("app")! });

export default app;
