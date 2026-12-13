//! Bingo: Auslosung der Spielerkarten und Gewinnpruefung (ohne Darstellung).
//!
//! Jede Spielerkarte ist ein Feld aus `n x n` Feldern mit einer zufaelligen Auswahl und
//! Anordnung der gewaehlten Zeichen; bei ungerader Feldgroesse ist die Mitte optional ein Joker.
//! Die Auslosung haengt **nur** vom Startwert, der Anzahl Zeichen und den Optionen ab: Sie nutzt
//! einen eigenen, festgelegten Zufallsgenerator (SplitMix64), damit ein Nachdruck auch mit einer
//! spaeteren Programmversion dieselben Karten ergibt. Daher keine externe Zufallsbibliothek, deren
//! Algorithmus sich zwischen Versionen aendern darf.
//!
//! Die Gewinnpruefung ([`BingoKarte::gewonnen`]) ist von der Druckausgabe unabhaengig und wird
//! auch fuer ein spaeteres Online-Bingo gebraucht.

use serde::{Deserialize, Serialize};

use crate::config::SpielOptionen;
use crate::error::{Error, Result};

/// Konstanten von SplitMix64 (Steele, Lea, Flood 2014).
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const SPLITMIX_MUL1: u64 = 0xBF58_476D_1CE4_E5B9;
const SPLITMIX_MUL2: u64 = 0x94D0_49BB_1331_11EB;
/// Versuche je Karte, eine noch nicht vorhandene Karte zu losen.
const VERSUCHE_JE_KARTE: usize = 50;
/// Ab so vielen Zeichen je Feld unterscheiden sich die Karten deutlich (Empfehlung, kein Muss).
pub const EMPFOHLENER_FAKTOR: usize = 2;

/// Deterministischer Zufallsgenerator (SplitMix64).
#[derive(Debug, Clone)]
pub struct Zufall(u64);

impl Zufall {
    pub fn new(startwert: u32) -> Self {
        Self(u64::from(startwert))
    }

    pub fn naechste(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(SPLITMIX_GAMMA);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(SPLITMIX_MUL1);
        z = (z ^ (z >> 27)).wrapping_mul(SPLITMIX_MUL2);
        z ^ (z >> 31)
    }

    /// Gleichverteilte Zahl in `0..grenze` (ohne Verzerrung durch den Rest). `grenze` > 0.
    pub fn bis(&mut self, grenze: usize) -> usize {
        let grenze = grenze as u64;
        let zone = u64::MAX - u64::MAX % grenze;
        loop {
            let z = self.naechste();
            if z < zone {
                return (z % grenze) as usize;
            }
        }
    }

    /// Mischt die Liste (Fisher-Yates).
    pub fn mische<T>(&mut self, liste: &mut [T]) {
        for i in (1..liste.len()).rev() {
            let j = self.bis(i + 1);
            liste.swap(i, j);
        }
    }
}

/// Feldgroesse und Joker einer Bingo-Runde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BingoFeld {
    /// Felder je Zeile und Spalte.
    pub groesse: usize,
    /// Mitte ist ein Joker (nur bei ungerader Groesse).
    pub joker: bool,
}

impl BingoFeld {
    /// Aus den Einstellungen; ein Joker bei gerader Groesse wird ignoriert (es gibt keine Mitte).
    pub fn aus(opt: &SpielOptionen) -> Self {
        let groesse = opt.bingo_feld as usize;
        Self { groesse, joker: opt.bingo_joker && groesse % 2 == 1 }
    }

    pub fn felder(&self) -> usize {
        self.groesse * self.groesse
    }

    /// Felder mit einem Zeichen (ohne Joker) = Mindestanzahl gewaehlter Zeichen.
    pub fn zeichen_je_karte(&self) -> usize {
        self.felder() - usize::from(self.joker)
    }

    /// Index des Jokers (Mitte), falls vorhanden.
    pub fn joker_index(&self) -> Option<usize> {
        self.joker.then_some(self.felder() / 2)
    }

    /// Vorgeschlagene Anzahl Zeichen: [`EMPFOHLENER_FAKTOR`] mal so viele wie Felder.
    pub fn empfohlene_zeichen(&self) -> usize {
        EMPFOHLENER_FAKTOR * self.zeichen_je_karte()
    }
}

/// Eine Spielerkarte: Felder zeilenweise, `None` = Joker, sonst Index des Zeichens in der Auswahl.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BingoKarte {
    pub felder: Vec<Option<usize>>,
}

impl BingoKarte {
    /// Hat die Karte eine volle Reihe, Spalte oder Diagonale? Der Joker zaehlt als getroffen.
    /// `gezogen(i)` sagt, ob das Zeichen `i` bereits gezogen wurde.
    pub fn gewonnen(&self, groesse: usize, gezogen: impl Fn(usize) -> bool) -> bool {
        let treffer = |zeile: usize, spalte: usize| {
            self.felder.get(zeile * groesse + spalte).is_some_and(|f| f.is_none_or(&gezogen))
        };
        let reihe = (0..groesse).any(|z| (0..groesse).all(|s| treffer(z, s)));
        let spalte = (0..groesse).any(|s| (0..groesse).all(|z| treffer(z, s)));
        let diagonale = (0..groesse).all(|i| treffer(i, i));
        let gegen = (0..groesse).all(|i| treffer(i, groesse - 1 - i));
        groesse > 0 && (reihe || spalte || diagonale || gegen)
    }
}

/// Ergebnis der Auslosung.
#[derive(Debug, Clone)]
pub struct Auslosung {
    pub karten: Vec<BingoKarte>,
    /// Es liessen sich nicht genug verschiedene Karten losen (sehr wenige Zeichen).
    pub doppelte: bool,
}

/// Lost `karten` Spielerkarten aus `zeichen` gewaehlten Zeichen.
pub fn lose_karten(zeichen: usize, feld: BingoFeld, karten: usize, startwert: u32) -> Result<Auslosung> {
    let noetig = feld.zeichen_je_karte();
    if feld.groesse == 0 {
        return Err(Error::Config("Bingo: Feldgroesse fehlt".into()));
    }
    if zeichen < noetig {
        return Err(Error::Config(format!(
            "Bingo {g}x{g}{j} braucht mindestens {noetig} Zeichen, gewählt sind {zeichen}",
            g = feld.groesse,
            j = if feld.joker { " mit Joker" } else { "" },
        )));
    }
    let mut zufall = Zufall::new(startwert);
    let mut alle: Vec<usize> = (0..zeichen).collect();
    let mut vorhanden = std::collections::HashSet::new();
    let mut ziehe = || {
        zufall.mische(&mut alle);
        let mut felder: Vec<Option<usize>> = alle[..noetig].iter().copied().map(Some).collect();
        if let Some(j) = feld.joker_index() {
            felder.insert(j, None);
        }
        BingoKarte { felder }
    };
    let mut liste = Vec::with_capacity(karten);
    for _ in 0..karten {
        // Gibt es nach allen Versuchen keine neue Karte, bleibt die letzte (doppelte) stehen
        let mut karte = ziehe();
        for _ in 1..VERSUCHE_JE_KARTE {
            if !vorhanden.contains(&karte) {
                break;
            }
            karte = ziehe();
        }
        vorhanden.insert(karte.clone());
        liste.push(karte);
    }
    Ok(Auslosung { doppelte: vorhanden.len() < liste.len(), karten: liste })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FELD_5: BingoFeld = BingoFeld { groesse: 5, joker: true };

    #[test]
    fn zufall_ist_reproduzierbar_und_festgelegt() {
        let a: Vec<u64> = {
            let mut z = Zufall::new(42);
            (0..3).map(|_| z.naechste()).collect()
        };
        let mut z = Zufall::new(42);
        assert_eq!(a, (0..3).map(|_| z.naechste()).collect::<Vec<_>>());
        // Festgelegter Algorithmus: der erste Wert darf sich zwischen Versionen nie aendern
        assert_eq!(Zufall::new(0).naechste(), 0xE220_A839_7B1D_CDAF);
        assert_ne!(Zufall::new(1).naechste(), Zufall::new(2).naechste());
    }

    #[test]
    fn bis_bleibt_im_bereich() {
        let mut z = Zufall::new(7);
        assert!((0..1000).all(|_| z.bis(3) < 3));
        assert_eq!(z.bis(1), 0);
    }

    #[test]
    fn feld_mit_und_ohne_joker() {
        let opt = SpielOptionen::default();
        assert_eq!(BingoFeld::aus(&opt), FELD_5);
        assert_eq!(FELD_5.zeichen_je_karte(), 24);
        assert_eq!(FELD_5.joker_index(), Some(12));
        assert_eq!(FELD_5.empfohlene_zeichen(), 48);
        let vier = BingoFeld::aus(&SpielOptionen { bingo_feld: 4, ..opt });
        assert!(!vier.joker, "4x4 hat keine Mitte");
        assert_eq!(vier.zeichen_je_karte(), 16);
    }

    #[test]
    fn karten_sind_reproduzierbar_verschieden_und_gueltig() {
        let a = lose_karten(48, FELD_5, 30, 1234).unwrap();
        let b = lose_karten(48, FELD_5, 30, 1234).unwrap();
        assert_eq!(a.karten, b.karten, "gleicher Startwert, gleiche Karten");
        assert!(!a.doppelte);
        assert_ne!(a.karten, lose_karten(48, FELD_5, 30, 1235).unwrap().karten);
        for k in &a.karten {
            assert_eq!(k.felder.len(), 25);
            assert_eq!(k.felder[12], None, "Joker in der Mitte");
            let mut zeichen: Vec<usize> = k.felder.iter().flatten().copied().collect();
            assert_eq!(zeichen.len(), 24);
            zeichen.sort_unstable();
            zeichen.dedup();
            assert_eq!(zeichen.len(), 24, "kein Zeichen doppelt auf einer Karte");
            assert!(zeichen.iter().all(|&i| i < 48));
        }
    }

    #[test]
    fn zu_wenige_zeichen_werden_abgelehnt() {
        let e = lose_karten(23, FELD_5, 1, 1).unwrap_err().to_string();
        assert!(e.contains("mindestens 24"), "{e}");
        assert!(lose_karten(24, FELD_5, 1, 1).is_ok());
    }

    #[test]
    fn doppelte_karten_werden_gemeldet() {
        // 3x3 ohne Joker mit genau 9 Zeichen: nur 9! Anordnungen, aber 2 Karten sind kein Problem
        let feld = BingoFeld { groesse: 3, joker: false };
        assert!(!lose_karten(9, feld, 2, 5).unwrap().doppelte);
        // 1x1: nur eine moegliche Karte
        let eins = BingoFeld { groesse: 1, joker: false };
        let a = lose_karten(1, eins, 3, 5).unwrap();
        assert_eq!(a.karten.len(), 3);
        assert!(a.doppelte);
    }

    #[test]
    fn gewinn_reihe_spalte_diagonale_mit_joker() {
        let karte = lose_karten(24, FELD_5, 1, 9).unwrap().karten.remove(0);
        let zeichen_in =
            |idx: &[usize]| -> Vec<usize> { idx.iter().filter_map(|&i| karte.felder[i]).collect() };
        let pruefe = |gezogen: Vec<usize>| karte.gewonnen(5, |z| gezogen.contains(&z));
        assert!(!pruefe(vec![]));
        assert!(pruefe(zeichen_in(&[0, 1, 2, 3, 4])), "erste Reihe");
        assert!(pruefe(zeichen_in(&[2, 7, 12, 17, 22])), "mittlere Spalte mit Joker");
        assert!(pruefe(zeichen_in(&[0, 6, 18, 24])), "Diagonale: Joker zaehlt");
        assert!(pruefe(zeichen_in(&[4, 8, 16, 20])), "Gegendiagonale");
        assert!(!pruefe(zeichen_in(&[0, 1, 2, 3])), "Reihe unvollstaendig");
        assert!(!pruefe(zeichen_in(&[0, 6, 18])), "Diagonale unvollstaendig");
    }
}
