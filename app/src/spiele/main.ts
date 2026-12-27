// Einstieg des Spiele-Servers (tz-spiele): Spielleitung mit Zugangscode; Online-Bingo (/bingo),
// Online-Schiffe-versenken (/schiffe) und Online-Memory (/memory) ohne Zugangscode (Teilnehmer und
// Leitung ueber ihre Links).
import { mount } from "svelte";
import "../app.css";
import BingoSeite from "../bingo/BingoSeite.svelte";
import MemorySeite from "../memory/MemorySeite.svelte";
import SchiffeSeite from "../schiffe/SchiffeSeite.svelte";
import SpieleApp from "./SpieleApp.svelte";

const pfad = location.pathname.replace(/\/+$/, "");
const ONLINE_SEITEN = { "/bingo": BingoSeite, "/schiffe": SchiffeSeite, "/memory": MemorySeite };
const seite = pfad in ONLINE_SEITEN ? ONLINE_SEITEN[pfad as keyof typeof ONLINE_SEITEN] : SpieleApp;
const app = mount(seite, { target: document.getElementById("app")! });

export default app;
