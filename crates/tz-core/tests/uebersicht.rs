//! Ende-zu-Ende-Tests der Uebersichtsblaetter: Projekte -> PDF, Vorschau und Uebersichtsdatei.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use base64::Engine;
use tz_core::compose::{HinweisArt, ZeichenSpec};
use tz_core::config::{DruckConfig, Layout};
use tz_core::fonts::Fonts;
use tz_core::job::{GrafikCache, KeinFortschritt};
use tz_core::katalog::{BlankoArt, VorlageRef};
use tz_core::uebersicht::{
    exportiere, pdf, pruefe_grafiken, Aufbau, Beschriftung, BlattFormat, Darstellung, GesuchteVorlage,
    Koffer, LabelLayout, Uebersicht, UebersichtAuftrag, UebersichtProjekt, UebersichtZeichen, Vorlagensuche,
    Zelle, GRAFIK_FEHLT,
};
use tz_core::Modus;

const SVG_VORLAGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="120" viewBox="0 0 200 120">
  <rect x="5" y="5" width="190" height="110" fill="#e30613"/>
</svg>"##;

/// Schriften nur einmal einlesen (dauert im Debug-Build mehrere Sekunden).
fn fonts() -> Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS.get_or_init(Fonts::system).clone()
}

fn vorlage(dir: &Path, name: &str) -> PathBuf {
    let ordner = dir.join("vorlagen/Feuerwehr/Einheiten");
    std::fs::create_dir_all(&ordner).unwrap();
    let pfad = ordner.join(format!("{name}.svg"));
    std::fs::write(&pfad, SVG_VORLAGE).unwrap();
    pfad
}

fn zeichen(id: &str, name: &str, pfad: PathBuf) -> UebersichtZeichen {
    UebersichtZeichen {
        id: id.into(),
        name: name.into(),
        kategorie: "Feuerwehr/Einheiten".into(),
        ausgeblendet: false,
        spec: ZeichenSpec {
            vorlage: VorlageRef::Datei { pfad },
            modus: Modus::OvStaerke,
            text: Some("Musterstadt".into()),
            ..Default::default()
        },
    }
}

fn zelle(id: &str, zeile: usize, spalte: usize) -> Zelle {
    Zelle { zeichen: Some(id.into()), zeile, spalte, ..Default::default() }
}

/// Ein S2- und ein S1-Projekt; "weg" zeigt auf eine Datei, die es nicht gibt.
fn uebersicht(dir: &Path) -> Uebersicht {
    let s1 = DruckConfig { layout: Layout::S1, ..Default::default() };
    Uebersicht {
        eigentuemer: "Ortsverband Musterstadt".into(),
        projekte: vec![
            UebersichtProjekt {
                id: "p1".into(),
                name: "Einheiten".into(),
                zeichen: vec![
                    zeichen("a", "Zug", vorlage(dir, "Zug")),
                    zeichen("weg", "Gibt es nicht", dir.join("fehlt.svg")),
                ],
                ..Default::default()
            },
            UebersichtProjekt {
                id: "p2".into(),
                name: "Doppelschilder".into(),
                config: s1,
                zeichen: vec![zeichen("d", "Trupp", vorlage(dir, "Trupp"))],
                ..Default::default()
            },
        ],
        koffer: vec![
            Koffer {
                ueberschrift: "Feuerwehr".into(),
                zellen: vec![zelle("a", 0, 0), Zelle { spalten: 2, ..zelle("d", 1, 0) }],
                ..Default::default()
            },
            Koffer {
                ueberschrift: "Reserve".into(),
                format: BlattFormat::A6,
                querformat: false,
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn suche(dir: &Path) -> Vorlagensuche {
    Vorlagensuche { ordner: dir.join("vorlagen"), weitere: Vec::new(), nur_in_ordnern: false }
}

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

#[test]
fn export_legt_blaetter_beschriftungen_und_datei_in_eigenes_verzeichnis() {
    let dir = tempfile::tempdir().unwrap();
    let a = UebersichtAuftrag {
        uebersicht: uebersicht(dir.path()),
        blaetter: true,
        beschriftungen: true,
        text_als_pfade: false,
        vorlagen_ordner: dir.path().join("vorlagen"),
        ziel_ordner: dir.path().join("out"),
    };
    let fonts = fonts();
    let cache = GrafikCache::new();
    let b = exportiere(&a, &suche(dir.path()), &fonts, &cache, &KeinFortschritt).unwrap();
    assert_eq!(b.dateien.len(), 2, "Blaetter und Beschriftungen sind getrennte Dateien");
    assert_eq!((b.anzahl_seiten, b.anzahl_zeichen), (3, 2), "2 Blaetter, 1 Bogen");
    let blaetter = std::fs::read(&b.dateien[0]).unwrap();
    assert_eq!(count(&blaetter, b"/Type /Page\n") + count(&blaetter, b"/Type /Page "), 2);
    assert_eq!(count(&blaetter, b"/Subtype /Image"), 0, "Vektor bleibt Vektor");

    // Die Datei enthaelt den ganzen Stand und laesst sich unveraendert wieder laden
    let text = std::fs::read_to_string(b.session_datei.unwrap()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!((&json["format"], &json["version"]), (&"tzdg-uebersicht".into(), &1.into()));
    let wieder: Uebersicht = serde_json::from_value(json["uebersicht"].clone()).unwrap();
    assert_eq!(wieder, a.uebersicht);
    assert!(!text.contains("e30613"), "Grafiken stecken nicht in der Datei");

    // Ein zweiter Export ueberschreibt nichts
    let zweiter = exportiere(&a, &suche(dir.path()), &fonts, &cache, &KeinFortschritt).unwrap();
    assert_ne!(zweiter.ordner, b.ordner);
}

#[test]
fn fehlende_grafik_wird_gemeldet_und_blockiert_nicht() {
    let dir = tempfile::tempdir().unwrap();
    let mut u = uebersicht(dir.path());
    u.koffer[0].zellen.push(zelle("weg", 3, 3));
    let fonts = fonts();
    let b = Aufbau::neu(&u, &suche(dir.path()), &fonts, &GrafikCache::new()).unwrap();
    let h: Vec<_> = b.hinweise.iter().filter(|h| h.hinweis.art == HinweisArt::GrafikFehlt).collect();
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].hinweis.text, GRAFIK_FEHLT);
    assert_eq!(h[0].zeichen, "Gibt es nicht (Spalte 4, Zeile 4)");
    assert!(pdf(&b.blaetter, "Test", false, &fonts).unwrap().starts_with(b"%PDF-"));
}

#[test]
fn grafik_wird_ueber_kategorie_und_name_wiedergefunden() {
    let dir = tempfile::tempdir().unwrap();
    let mut u = uebersicht(dir.path());
    let echt = vorlage(dir.path(), "Zug");
    let setze = |u: &mut Uebersicht, pfad: &str| {
        u.projekte[0].zeichen[0].spec.vorlage = VorlageRef::Datei { pfad: pfad.into() }
    };
    // Pfad eines Windows-Rechners
    setze(&mut u, r"C:\Vorlagen\Feuerwehr\Einheiten\Zug.svg");
    let status = pruefe_grafiken(&u, &suche(dir.path()));
    assert_eq!(status[0].pfad.as_deref(), Some(echt.as_path()));
    assert!(status[1].fehlt && !status[2].fehlt);

    // Kein Ausbruch aus dem Vorlagenordner
    std::fs::write(dir.path().join("Geheim.svg"), SVG_VORLAGE).unwrap();
    for (kategorie, name) in [("..", "Geheim"), ("Feuerwehr/../..", "Geheim"), ("", "../Geheim")] {
        u.projekte[0].zeichen[0].kategorie = kategorie.into();
        u.projekte[0].zeichen[0].name = name.into();
        assert!(pruefe_grafiken(&u, &suche(dir.path()))[0].fehlt, "{kategorie} {name}");
    }
    // Gespeicherter Pfad ausserhalb: am PC erlaubt, in der Web-App nicht
    let geheim = dir.path().join("Geheim.svg");
    setze(&mut u, &geheim.to_string_lossy());
    assert!(!pruefe_grafiken(&u, &suche(dir.path()))[0].fehlt);
    let web = Vorlagensuche { nur_in_ordnern: true, ..suche(dir.path()) };
    assert!(pruefe_grafiken(&u, &web)[0].fehlt);
}

#[test]
fn vorlagen_anderer_rechner_finden() {
    let dir = tempfile::tempdir().unwrap();
    let ordner = dir.path().join("vorlagen");
    for datei in
        ["THW/GKW.svg", "Neu/Umgezogen.svg", "A/Doppelt.svg", "B/Doppelt.svg", "A/Beides.png", "B/Beides.svg"]
    {
        let pfad = ordner.join(datei);
        std::fs::create_dir_all(pfad.parent().unwrap()).unwrap();
        std::fs::write(pfad, SVG_VORLAGE).unwrap();
    }
    let gesucht = |kategorie: &str, name: &str| GesuchteVorlage {
        pfad: format!("C:\\Vorlagen\\{kategorie}\\{name}.svg").into(),
        kategorie: kategorie.into(),
        name: name.into(),
    };
    let web = Vorlagensuche { ordner: ordner.clone(), weitere: Vec::new(), nur_in_ordnern: true };
    let gefunden = web.finde_alle(&[
        gesucht("THW", "GKW"),
        gesucht("Alt", "Umgezogen"),
        gesucht("Alt", "Doppelt"),
        gesucht("B", "Doppelt"),
        gesucht("Alt", "Beides"),
        gesucht("..", "Geheim"),
    ]);
    assert_eq!(gefunden[0], Some(ordner.join("THW/GKW.svg")), "Kategorie und Name");
    assert_eq!(gefunden[1], Some(ordner.join("Neu/Umgezogen.svg")), "nur der Name, eindeutig");
    assert_eq!(gefunden[2], None, "mehrdeutig");
    assert_eq!(gefunden[3], Some(ordner.join("B/Doppelt.svg")));
    assert_eq!(gefunden[4], Some(ordner.join("B/Beides.svg")), "gleiche Endung entscheidet");
    assert_eq!(gefunden[5], None);
}

/// Farbe des Pixels an einer Stelle der Seite (mm).
fn pixel(png: &[u8], dpi: f64, x: f64, y: f64) -> [u8; 3] {
    let bild = resvg::tiny_skia::Pixmap::decode_png(png).unwrap();
    let px = |mm: f64| (mm / 25.4 * dpi) as u32;
    let p = bild.pixel(px(x), px(y)).unwrap();
    [p.red(), p.green(), p.blue()]
}

#[test]
fn zeichen_liegen_in_ihrer_zelle() {
    const DPI: f64 = 72.0;
    let dir = tempfile::tempdir().unwrap();
    let fonts = fonts();
    let u = uebersicht(dir.path());
    let geo = u.koffer[0].geometrie();
    let png = |u: &Uebersicht| {
        let b = Aufbau::neu(u, &suche(dir.path()), &fonts, &GrafikCache::new()).unwrap();
        b.blaetter[0].png(&fonts, DPI).unwrap()
    };
    let punkt =
        |zeile: f64, spalte: f64| (geo.raster.x + spalte * geo.zelle_w, geo.raster.y + zeile * geo.zelle_h);
    let mut nur_grafik = u.clone();
    nur_grafik.koffer[0].darstellung_s1 = Darstellung::Grafik;
    let bild = png(&nur_grafik);
    let rot = [227, 6, 19];
    let (x, y) = punkt(0.5, 0.5);
    assert_eq!(pixel(&bild, DPI, x, y), rot, "S2 in der Mitte seiner Zelle");
    let (x, y) = punkt(1.5, 0.75);
    assert_eq!(pixel(&bild, DPI, x, y), rot, "S1 liegt mittig ueber zwei Zellen");
    let (x, y) = punkt(2.5, 2.5);
    assert_eq!(pixel(&bild, DPI, x, y), [255, 255, 255], "Leere Zelle");

    // „Dateiname“ zeigt die Grafik, der Name steht im Text der Zelle
    let mut dateiname = nur_grafik.clone();
    dateiname.koffer[0].darstellung = Darstellung::Dateiname;
    dateiname.koffer[0].darstellung_s1 = Darstellung::Dateiname;
    assert_eq!(png(&dateiname), png(&nur_grafik));

    // Vorgabe fuer S1 ist wie exportiert: Die Grafik sitzt links, rechts stehen Schreiblinien
    let bild = png(&u);
    let (x, y) = punkt(0.5, 0.5);
    assert_eq!(pixel(&bild, DPI, x, y), rot, "S2 bleibt nur Grafik");
    let (x, y) = punkt(1.35, 0.55);
    assert_eq!(pixel(&bild, DPI, x, y), rot, "Grafik in der linken Haelfte");
    let (x, y) = punkt(1.35, 1.45);
    assert_ne!(pixel(&bild, DPI, x, y), rot, "rechte Haelfte ohne Grafik");
}

#[test]
fn ungueltige_belegung_wird_abgelehnt() {
    let dir = tempfile::tempdir().unwrap();
    let mit = |z: Zelle| {
        let mut u = uebersicht(dir.path());
        u.koffer[0].zellen.push(z);
        u.pruefe()
    };
    assert!(uebersicht(dir.path()).pruefe().is_empty());
    assert!(mit(zelle("a", 0, 0))[0].contains("doppelt belegt"));
    assert!(mit(zelle("a", 6, 0))[0].contains("außerhalb"));
    assert!(mit(Zelle { spalten: usize::MAX, ..zelle("a", 2, 1) })[0].contains("außerhalb"));
    assert!(mit(zelle("d", 3, 0))[0].contains("zwei Zellen"));
    assert!(mit(zelle("x", 3, 0))[0].contains("nicht in der Übersicht"));
    assert!(mit(Zelle { farbe: "rot".into(), ..zelle("a", 3, 0) })[0].contains("Farbe"));
    let mut u = uebersicht(dir.path());
    u.koffer[0].spalten = 0;
    assert!(u.pruefe()[0].contains("Raster"));
    u = uebersicht(dir.path());
    u.beschriftung.breite_mm = 290.0;
    assert!(u.pruefe()[0].contains("nicht auf DIN A4"));
}

#[test]
fn logo_text_und_blanko_auf_allen_formaten() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = fonts();
    let mut u = uebersicht(dir.path());
    let b64 = base64::engine::general_purpose::STANDARD.encode(SVG_VORLAGE);
    u.logo = Some(format!("data:image/svg+xml;base64,{b64}"));
    u.projekte[0].zeichen.push(UebersichtZeichen {
        id: "blanko".into(),
        name: "Blanko".into(),
        spec: ZeichenSpec { vorlage: VorlageRef::Blanko { blanko: BlankoArt::Leer }, ..Default::default() },
        ..Default::default()
    });
    u.koffer[0].zellen.push(zelle("blanko", 4, 4));
    u.koffer[0].zellen.push(Zelle {
        zeile: 0,
        spalte: 4,
        zeilen: 2,
        spalten: 2,
        text: "Magnete, Folienstifte\nund Schwamm".into(),
        fett: true,
        ..Default::default()
    });
    for format in BlattFormat::ALLE {
        for querformat in [true, false] {
            u.koffer[0].format = format;
            u.koffer[0].querformat = querformat;
            let b = Aufbau::neu(&u, &suche(dir.path()), &fonts, &GrafikCache::new()).unwrap();
            pdf(&b.blaetter, "Test", true, &fonts).unwrap();
            pdf(&b.beschriftungen, "Test", false, &fonts).unwrap();
        }
    }
    u.logo = Some("data:text/plain;base64,eA==".into());
    assert!(Aufbau::neu(&u, &suche(dir.path()), &fonts, &GrafikCache::new()).is_err());
}

#[test]
fn langer_text_wird_verkleinert_oder_gemeldet() {
    let dir = tempfile::tempdir().unwrap();
    let mut u = uebersicht(dir.path());
    let mut z = zelle("a", 4, 4);
    z.text = "Fachgruppe Wasserschaden und Pumpen mit sehr langem Namen".into();
    z.schrift_pt = 14.0;
    u.koffer[0].zellen.push(z.clone());
    let arten = |u: &Uebersicht| -> Vec<HinweisArt> {
        let b = Aufbau::neu(u, &suche(dir.path()), &fonts(), &GrafikCache::new()).unwrap();
        b.hinweise.iter().map(|h| h.hinweis.art).collect()
    };
    assert!(arten(&u).contains(&HinweisArt::TextVerkleinert));
    u.koffer[0].zellen.last_mut().unwrap().text = "Wort ".repeat(400);
    assert!(arten(&u).contains(&HinweisArt::TextZuLang));
}

#[test]
fn nummer_automatisch_oder_eigene() {
    let mut u = Uebersicht { koffer: vec![Koffer::default(); 3], ..Default::default() };
    assert_eq!(u.nummer(1), "Koffer 2 von 3");
    u.bezeichnung = "Box".into();
    u.koffer[1].nummer = " B7 ".into();
    assert_eq!((u.nummer(0), u.nummer(1)), ("Box 1 von 3".to_string(), "B7".to_string()));
}

#[test]
fn aufteilung_der_beschriftung_mit_und_ohne_nummer() {
    const DPI: f64 = 100.0;
    let dir = tempfile::tempdir().unwrap();
    let fonts = fonts();
    let mut u = Uebersicht::default();
    let b64 = base64::engine::general_purpose::STANDARD.encode(SVG_VORLAGE);
    u.logo = Some(format!("data:image/svg+xml;base64,{b64}"));
    let bild = |u: &Uebersicht| {
        let b = Aufbau::neu(u, &suche(dir.path()), &fonts, &GrafikCache::new()).unwrap();
        b.beschriftungen[0].png(&fonts, DPI).unwrap()
    };
    // Bogenrand 10 mm; Logo 6 mm neben dem linken bzw. rechten Rand der ersten Beschriftung
    let (rand, l) = (10.0, u.beschriftung);
    let y = rand + l.hoehe_mm / 2.0;
    let rot = [227, 6, 19];
    for layout in [LabelLayout::LogoLinks, LabelLayout::Zentriert, LabelLayout::LogoRechts] {
        u.beschriftung.layout = layout;
        let bilder = [true, false].map(|nummer_zeigen| {
            u.beschriftung.nummer_zeigen = nummer_zeigen;
            bild(&u)
        });
        assert_ne!(bilder[0], bilder[1], "{layout:?}: Nummer");
        for png in &bilder {
            let links = pixel(png, DPI, rand + 6.0, y) == rot;
            let rechts = pixel(png, DPI, rand + l.breite_mm - 6.0, y) == rot;
            assert_eq!(
                (links, rechts),
                if layout == LabelLayout::LogoRechts { (false, true) } else { (true, false) }
            );
        }
    }

    // Zentriert: Farbiger Text liegt gleich weit links und rechts der Mitte
    u.beschriftung = Beschriftung { layout: LabelLayout::Zentriert, nummer_zeigen: false, ..u.beschriftung };
    u.koffer[0].ueberschrift = "HHHH".into();
    let png = resvg::tiny_skia::Pixmap::decode_png(&bild(&u)).unwrap();
    let px = |mm: f64| (mm / 25.4 * DPI) as u32;
    let belegt: Vec<u32> = (px(rand + 50.0)..px(rand + 110.0))
        .filter(|x| (px(rand + 5.0)..px(rand + 25.0)).any(|y| png.pixel(*x, y).unwrap().red() < 128))
        .collect();
    let mitte = f64::from(belegt[0] + belegt[belegt.len() - 1]) / 2.0 / DPI * 25.4;
    assert!((mitte - (rand + l.breite_mm / 2.0)).abs() < 0.5, "Mitte bei {mitte}");

    // Aeltere Dateien ohne die Felder sehen aus wie bisher
    let alt: Uebersicht = serde_json::from_str(r#"{"koffer":[{}],"beschriftung":{}}"#).unwrap();
    assert!(alt.beschriftung.nummer_zeigen && alt.koffer[0].nummer_zeigen);
    assert_eq!(alt.beschriftung.layout, LabelLayout::LogoLinks);
}
