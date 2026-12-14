// Einstieg des Spiele-Servers (tz-spiele): Spielleitung mit Zugangscode, Online-Bingo unter
// /bingo ohne Zugangscode (Teilnehmer und Leitung ueber ihre Links).
import { mount } from "svelte";
import "../app.css";
import BingoSeite from "../bingo/BingoSeite.svelte";
import SpieleApp from "./SpieleApp.svelte";

const istBingo = location.pathname.replace(/\/+$/, "") === "/bingo";
const app = mount(istBingo ? BingoSeite : SpieleApp, { target: document.getElementById("app")! });

export default app;
