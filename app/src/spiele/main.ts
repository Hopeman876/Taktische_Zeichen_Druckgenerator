// Einstieg des Spiele-Servers (tz-spiele): Spielleitung mit Zugangscode, Online-Bingo unter
// /bingo und Online-Schiffe-versenken unter /schiffe ohne Zugangscode (Teilnehmer und Leitung
// ueber ihre Links).
import { mount } from "svelte";
import "../app.css";
import BingoSeite from "../bingo/BingoSeite.svelte";
import SchiffeSeite from "../schiffe/SchiffeSeite.svelte";
import SpieleApp from "./SpieleApp.svelte";

const pfad = location.pathname.replace(/\/+$/, "");
const seite = pfad === "/bingo" ? BingoSeite : pfad === "/schiffe" ? SchiffeSeite : SpieleApp;
const app = mount(seite, { target: document.getElementById("app")! });

export default app;
