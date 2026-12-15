//! Ende-zu-Ende-Tests der Spiele: Vorlagen -> Memory/Quiz-PDF und Seitenvorschau.

use std::path::Path;

use tz_core::config::DruckConfig;
use tz_core::fonts::Fonts;
use tz_core::job::{GrafikCache, KeinFortschritt};
use tz_core::katalog::VorlageRef;
use tz_core::spiel::{exportiere_spiel, SeitenArt, Spiel, SpielAuftrag, SpielZeichen, Spielart};

const SVG_VORLAGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200" viewBox="0 0 200 200">
  <path d="M20 40 H180 V160 H20 Z" fill="none" stroke="#00467f" stroke-width="8"/>
  <path d="M20 40 L180 160 M180 40 L20 160" stroke="#00467f" stroke-width="6"/>
</svg>"##;

fn zeichen(dir: &Path, anzahl: usize) -> Vec<SpielZeichen> {
    let pfad = dir.join("Fuehrungs_trupp.svg");
    std::fs::write(&pfad, SVG_VORLAGE).unwrap();
    (0..anzahl)
        .map(|i| SpielZeichen {
            vorlage: VorlageRef::Datei { pfad: pfad.clone() },
            name: (i % 2 == 1).then(|| format!("Zeichen {i}")),
        })
        .collect()
}

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

#[test]
fn memory_pdf_hat_abwechselnd_grafik_und_textseiten() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let a = SpielAuftrag {
        art: Spielart::Memory,
        zeichen: zeichen(dir.path(), 25),
        config: DruckConfig::default(),
        ziel_ordner: dir.path().join("out"),
    };
    let bericht = exportiere_spiel(&a, &fonts, &GrafikCache::new(), &KeinFortschritt).unwrap();
    // 25 Zeichen, 20 je Seite -> 2 Bloecke zu je 2 Seiten
    assert_eq!(bericht.anzahl_seiten, 4);
    assert_eq!(bericht.anzahl_zeichen, 25);
    assert_eq!(bericht.dateien.len(), 1);
    let pdf = std::fs::read(&bericht.dateien[0]).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(count(&pdf, b"/Type /Page\n") + count(&pdf, b"/Type /Page "), 4);
    assert!(count(&pdf, b"/Subtype /Image") == 0, "Vektor bleibt Vektor");
}

#[test]
fn quiz_hat_quiz_und_loesungsseiten_ohne_schnittkanten() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let cache = GrafikCache::new();
    let z = zeichen(dir.path(), 3);
    let spiel = Spiel::vorbereiten(Spielart::Quiz, &z, &DruckConfig::default(), &fonts, &cache).unwrap();
    let arten: Vec<SeitenArt> = spiel.plan().iter().map(|p| p.art).collect();
    assert_eq!(arten, [SeitenArt::Quiz, SeitenArt::Loesung]);
    assert_eq!(spiel.namen(), ["Fuehrungs trupp", "Zeichen 1", "Fuehrungs trupp"]);
    assert!(spiel.vorschau_png(2, &fonts, 50.0).is_err(), "Seite 3 gibt es nicht");
    let pdf = spiel.pdf(&fonts).unwrap();
    assert_eq!(count(&pdf, b"/Type /Page\n") + count(&pdf, b"/Type /Page "), 2);
}

#[test]
fn quiz_ist_querformat_mit_durchlaufenden_zeilen() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let cache = GrafikCache::new();
    // 40 Zeichen, 8 Spalten: 4 Zeilen je Seite, die 5. Zeile kommt auf die Folgeseite
    let z = zeichen(dir.path(), 40);
    let spiel = Spiel::vorbereiten(Spielart::Quiz, &z, &DruckConfig::default(), &fonts, &cache).unwrap();
    assert_eq!((spiel.layout().spalten, spiel.layout().zeilen), (8, 4));
    let arten: Vec<SeitenArt> = spiel.plan().iter().map(|p| p.art).collect();
    assert_eq!(arten, [SeitenArt::Quiz, SeitenArt::Loesung, SeitenArt::Quiz, SeitenArt::Loesung]);
    let png = spiel.vorschau_png(2, &fonts, 100.0).unwrap();
    let bild = image::load_from_memory(&png).unwrap();
    // A4 quer bei 100 dpi: 297 x 210 mm
    assert_eq!((bild.width(), bild.height()), (1169, 827));
    let pdf = spiel.pdf(&fonts).unwrap();
    assert_eq!(count(&pdf, b"/Type /Page\n") + count(&pdf, b"/Type /Page "), 4);
}

#[test]
fn spiel_export_legt_sitzungsdatei_ab_die_als_auftrag_lesbar_ist() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    for art in [Spielart::Memory, Spielart::Quiz] {
        let a = SpielAuftrag {
            art,
            zeichen: zeichen(dir.path(), 3),
            config: DruckConfig::default(),
            ziel_ordner: dir.path().join("out"),
        };
        let bericht = exportiere_spiel(&a, &fonts, &GrafikCache::new(), &KeinFortschritt).unwrap();
        let datei = bericht.session_datei.expect("Sitzungsdatei");
        assert_eq!(datei.parent(), Some(bericht.ordner.as_path()));
        assert!(datei.to_string_lossy().ends_with(".tzdg-spiel.json"));
        let text = std::fs::read_to_string(&datei).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["format"], "tzdg-spiel");
        assert_eq!(json["zeichen"].as_array().unwrap().len(), 3);
        // Dieselbe Datei ist ein gueltiger Auftrag fuer die CLI
        let zurueck: SpielAuftrag = serde_json::from_str(&text).unwrap();
        assert_eq!(zurueck.art, art);
        assert_eq!(zurueck.zeichen, a.zeichen);
    }
}

#[test]
fn vorschau_ist_a4_und_leere_auswahl_wird_abgelehnt() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let cache = GrafikCache::new();
    let z = zeichen(dir.path(), 4);
    let spiel = Spiel::vorbereiten(Spielart::Memory, &z, &DruckConfig::default(), &fonts, &cache).unwrap();
    let png = spiel.vorschau_png(1, &fonts, 100.0).unwrap();
    let bild = image::load_from_memory(&png).unwrap();
    // A4 hoch bei 100 dpi: 210 x 297 mm
    assert_eq!((bild.width(), bild.height()), (827, 1169));
    assert!(Spiel::vorbereiten(Spielart::Memory, &[], &DruckConfig::default(), &fonts, &cache).is_err());
}

#[test]
fn nicht_lesbare_vorlagen_werden_gemeldet() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let kaputt = dir.path().join("Kaputt.svg");
    std::fs::write(&kaputt, "<svg kein xml").unwrap();
    let z = vec![SpielZeichen { vorlage: VorlageRef::Datei { pfad: kaputt }, name: None }];
    let fehler = Spiel::vorbereiten(Spielart::Quiz, &z, &DruckConfig::default(), &fonts, &GrafikCache::new())
        .err()
        .expect("Fehler")
        .to_string();
    assert!(fehler.contains("#1"), "{fehler}");
}

fn bingo_cfg(feld: u32, karten: u32, startwert: u32) -> DruckConfig {
    let mut cfg = DruckConfig::default();
    cfg.spiel.bingo_feld = feld;
    cfg.spiel.bingo_karten = karten;
    cfg.spiel.bingo_startwert = startwert;
    cfg
}

#[test]
fn bingo_hat_spielerkarten_ziehkarten_und_kontrollliste() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let cache = GrafikCache::new();
    // 5x5 mit Joker: 24 Zeichen reichen, 3 Karten auf 3 Seiten (A4 hoch)
    let z = zeichen(dir.path(), 24);
    let spiel = Spiel::vorbereiten(Spielart::Bingo, &z, &bingo_cfg(5, 3, 7), &fonts, &cache).unwrap();
    let arten: Vec<SeitenArt> = spiel.plan().iter().map(|p| p.art).collect();
    assert_eq!(
        arten,
        [
            SeitenArt::Spielerkarten,
            SeitenArt::Spielerkarten,
            SeitenArt::Spielerkarten,
            SeitenArt::Ziehkarten,
            SeitenArt::Ziehkarten,
            SeitenArt::Kontrollliste
        ]
    );
    assert_eq!(spiel.bingo_karten().len(), 3);
    assert!(
        spiel
            .hinweise()
            .iter()
            .any(|h| h.position == 0 && h.hinweis.text.contains("Empfohlen sind mindestens 48")),
        "wenige Zeichen werden gemeldet"
    );
    let png = spiel.vorschau_png(0, &fonts, 50.0).unwrap();
    let bild = image::load_from_memory(&png).unwrap();
    assert!(bild.height() > bild.width(), "5x5 auf A4 hoch");
    let pdf = spiel.pdf(&fonts).unwrap();
    assert_eq!(count(&pdf, b"/Type /Page\n") + count(&pdf, b"/Type /Page "), 6);
    assert!(count(&pdf, b"/Subtype /Image") == 0, "Vektor bleibt Vektor");

    // Gleicher Startwert ergibt dieselben Karten, ein anderer andere
    let gleich = Spiel::vorbereiten(Spielart::Bingo, &z, &bingo_cfg(5, 3, 7), &fonts, &cache).unwrap();
    assert_eq!(gleich.bingo_karten(), spiel.bingo_karten());
    let anders = Spiel::vorbereiten(Spielart::Bingo, &z, &bingo_cfg(5, 3, 8), &fonts, &cache).unwrap();
    assert_ne!(anders.bingo_karten(), spiel.bingo_karten());
}

#[test]
fn bingo_kleine_felder_zu_zweit_quer_und_zu_wenige_zeichen() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let cache = GrafikCache::new();
    let z = zeichen(dir.path(), 20);
    let spiel = Spiel::vorbereiten(Spielart::Bingo, &z, &bingo_cfg(4, 3, 1), &fonts, &cache).unwrap();
    let karten_seiten = spiel.plan().iter().filter(|p| p.art == SeitenArt::Spielerkarten).count();
    assert_eq!(karten_seiten, 2, "3 Karten, zwei je Seite");
    let png = spiel.vorschau_png(0, &fonts, 50.0).unwrap();
    let bild = image::load_from_memory(&png).unwrap();
    assert!(bild.width() > bild.height(), "4x4 auf A4 quer");

    let e = Spiel::vorbereiten(Spielart::Bingo, &z[..15], &bingo_cfg(4, 3, 1), &fonts, &cache)
        .err()
        .expect("15 Zeichen reichen nicht fuer 4x4");
    assert!(e.to_string().contains("mindestens 16"), "{e}");
}

#[test]
fn bingo_export_schreibt_pdf_und_sitzung_mit_startwert() {
    let dir = tempfile::tempdir().unwrap();
    let fonts = Fonts::system();
    let a = SpielAuftrag {
        art: Spielart::Bingo,
        zeichen: zeichen(dir.path(), 9),
        config: bingo_cfg(3, 2, 4711),
        ziel_ordner: dir.path().join("out"),
    };
    let bericht = exportiere_spiel(&a, &fonts, &GrafikCache::new(), &KeinFortschritt).unwrap();
    // 1 Seite Spielerkarten (2 je Seite), 1 Seite Ziehkarten, 1 Seite Kontrollliste
    assert_eq!(bericht.anzahl_seiten, 3);
    assert!(bericht.dateien[0].to_string_lossy().contains("Bingo"));
    let text = std::fs::read_to_string(bericht.session_datei.unwrap()).unwrap();
    let zurueck: SpielAuftrag = serde_json::from_str(&text).unwrap();
    assert_eq!(zurueck.config.spiel.bingo_startwert, 4711);
    assert!(bericht.bericht_datei.is_some(), "Hinweis: Karten aehneln sich");
}
