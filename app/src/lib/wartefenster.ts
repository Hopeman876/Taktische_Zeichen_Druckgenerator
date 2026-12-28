// Neuer Tab fuer ein Online-Spiel. Er muss schon beim Klick aufgehen, sonst blockiert ihn der Browser
// als Popup. Bis der Server den Leitungslink liefert, steht darin ein Hinweis statt einer leeren Seite.

const TITEL = "Spiel wird vorbereitet …";
const HINWEIS = "Die Zeichen werden geladen. Bei vielen Zeichen kann das einen Moment dauern.";

/** Eigene Farben, denn die Stile der App gelten im neuen Tab nicht (Werte wie in `app.css`). */
const STIL = `
  :root { color-scheme: light dark; font-family: "Segoe UI", system-ui, -apple-system, Roboto, Arial, sans-serif; }
  body {
    margin: 0; min-height: 100vh; padding: 24px; box-sizing: border-box;
    display: grid; place-content: center; justify-items: center; text-align: center;
    background: #f4f5f7; color: #1c2430;
  }
  h1 { font-size: 22px; margin: 20px 0 8px; }
  p { font-size: 16px; margin: 0; color: #5d6b7c; }
  .kreis {
    width: 40px; height: 40px; box-sizing: border-box; border-radius: 50%;
    border: 4px solid #d9dee5; border-top-color: #00467f; animation: drehen 1s linear infinite;
  }
  @keyframes drehen { to { transform: rotate(360deg); } }
  @media (prefers-color-scheme: dark) {
    body { background: #14181d; color: #e6e9ee; }
    p { color: #9aa6b4; }
    .kreis { border-color: #333b45; border-top-color: #5aa2e0; }
  }
  @media (prefers-reduced-motion: reduce) { .kreis { animation: none; } }
`;

/** Oeffnet den Tab mit Wartehinweis; `null`, wenn der Browser ihn blockiert. */
export function wartefensterOeffnen(): Window | null {
  const fenster = window.open("", "_blank");
  if (!fenster) return null;
  const d = fenster.document;
  d.documentElement.lang = "de";
  d.title = TITEL;
  const element = (tag: string, text = ""): HTMLElement => {
    const e = d.createElement(tag);
    e.textContent = text;
    return e;
  };
  const viewport = d.createElement("meta");
  viewport.name = "viewport";
  viewport.content = "width=device-width, initial-scale=1";
  d.head.append(viewport, element("style", STIL));
  const kreis = element("div");
  kreis.className = "kreis";
  d.body.append(kreis, element("h1", TITEL), element("p", HINWEIS));
  return fenster;
}
