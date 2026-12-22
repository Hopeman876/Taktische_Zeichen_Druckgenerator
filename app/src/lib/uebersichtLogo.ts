// Logo fuer Uebersichtsblatt und Beschriftungen als Data-URL lesen.

/** Dateitypen im Auswahldialog. */
export const LOGO_ACCEPT = ".png,.jpg,.jpeg,.svg,.webp";
/** Laengste Kante eines Rasterlogos: reicht fuer 300 DPI bei 13 cm Breite. */
const KANTE_MAX_PX = 1600;
const UNLESBAR = "Das Logo ist nicht lesbar. Möglich sind PNG, JPG und SVG.";

function alsDataUrl(b: Blob): Promise<string> {
  return new Promise((fertig, fehler) => {
    const r = new FileReader();
    r.onload = () => fertig(r.result as string);
    r.onerror = () => fehler(new Error(UNLESBAR));
    r.readAsDataURL(b);
  });
}

async function bildLaden(url: string): Promise<HTMLImageElement> {
  const bild = new Image();
  bild.src = url;
  try {
    await bild.decode();
  } catch {
    throw new Error(UNLESBAR);
  }
  return bild;
}

/** Liest PNG, JPG und SVG unveraendert; sehr grosse und andere Rasterbilder werden zu PNG. */
export async function logoLesen(datei: File): Promise<string> {
  const svg = /\.svg$/i.test(datei.name);
  // Manche Systeme melden fuer SVG keinen oder einen falschen Typ
  const url = await alsDataUrl(svg ? new Blob([await datei.arrayBuffer()], { type: "image/svg+xml" }) : datei);
  const bild = await bildLaden(url);
  const kante = Math.max(bild.naturalWidth, bild.naturalHeight);
  if (svg || (["image/png", "image/jpeg"].includes(datei.type) && kante <= KANTE_MAX_PX)) return url;
  const s = Math.min(1, KANTE_MAX_PX / kante);
  const flaeche = document.createElement("canvas");
  flaeche.width = Math.round(bild.naturalWidth * s);
  flaeche.height = Math.round(bild.naturalHeight * s);
  flaeche.getContext("2d")!.drawImage(bild, 0, 0, flaeche.width, flaeche.height);
  return flaeche.toDataURL("image/png");
}
