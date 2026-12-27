//! Spielregeln des Online-Memorys, ohne Datenbank und ohne Netz (dadurch einfach zu testen).
//!
//! - Jedes Paar besteht aus der Karte mit dem Zeichen und ihrem **Gegenstueck** (Name oder
//!   hinterlegtes Bild). Alle Karten liegen gemischt auf einem gemeinsamen Feld.
//! - Eine Partei (ein Mitspieler oder ein Team) deckt zwei Karten auf. Passen sie zusammen, gehoert
//!   ihr das Paar und sie ist noch einmal dran. Sonst bleiben die Karten kurz offen liegen, werden
//!   wieder verdeckt, und die naechste Partei ist dran.
//! - Sind alle Paare gefunden, gewinnt die Partei mit den meisten Paaren (bei Gleichstand mehrere).

use serde::{Deserialize, Serialize};
use tz_core::bingo::Zufall;

/// Karten je Paar und gleichzeitig offene Karten je Zug.
pub const KARTEN_JE_PAAR: usize = 2;

/// Welche Haelfte eines Paares eine Karte zeigt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seite {
    /// Das taktische Zeichen.
    Zeichen,
    /// Name oder hinterlegtes Bild.
    Gegenstueck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Karte {
    /// Zeichen-Nummer der Sitzung; zwei Karten mit gleicher Nummer sind ein Paar.
    pub zeichen: usize,
    pub seite: Seite,
}

/// Wer mitspielt: ein Mitspieler oder ein Team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partei {
    pub id: i64,
    pub name: String,
    pub paare: usize,
    /// Waehrend der Runde entfernt: kommt nicht mehr dran, die Paare bleiben gezaehlt.
    #[serde(default)]
    pub weg: bool,
}

impl Partei {
    pub fn neu(id: i64, name: impl Into<String>) -> Self {
        Self { id, name: name.into(), paare: 0, weg: false }
    }
}

/// Ein gefundenes Paar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fund {
    pub zeichen: usize,
    /// Kennung der Partei, der das Paar gehoert.
    pub partei: i64,
    /// Wer die zweite Karte aufgedeckt hat (`None` = stellvertretend die Leitung).
    pub von: Option<String>,
}

/// Ergebnis eines Aufdeckens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zug {
    ErsteKarte,
    Paar,
    /// Kein Paar: die Karten bleiben bis zum Ablauf offen liegen.
    Daneben,
}

/// Eine Runde. Zeiten sind Unix-Millisekunden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partie {
    pub karten: Vec<Karte>,
    /// Parteien in Zugreihenfolge.
    pub parteien: Vec<Partei>,
    /// Zwei Teams (sonst spielt jeder fuer sich).
    pub teams: bool,
    /// Index in `parteien`.
    pub am_zug: usize,
    /// Kennung der Partei, die begonnen hat.
    pub beginner: i64,
    /// Offene, noch nicht zugeordnete Karten (hoechstens [`KARTEN_JE_PAAR`]).
    pub offen: Vec<usize>,
    /// Bis dahin bleiben zwei nicht passende Karten offen.
    pub offen_bis: i64,
    pub gefunden: Vec<Fund>,
    /// Vollstaendige Zuege (je zwei Karten).
    pub zuege: usize,
    pub laeuft: bool,
}

impl Partie {
    /// Neue Runde: je Zeichen zwei Karten, gemischt. `parteien` darf nicht leer sein.
    pub fn neu(
        zeichen: &[usize],
        parteien: Vec<Partei>,
        teams: bool,
        am_zug: usize,
        zufall: &mut Zufall,
    ) -> Self {
        let mut karten: Vec<Karte> = zeichen
            .iter()
            .flat_map(|&zeichen| [Seite::Zeichen, Seite::Gegenstueck].map(|seite| Karte { zeichen, seite }))
            .collect();
        zufall.mische(&mut karten);
        let am_zug = am_zug.min(parteien.len().saturating_sub(1));
        Self {
            karten,
            beginner: parteien.get(am_zug).map_or(0, |p| p.id),
            parteien,
            teams,
            am_zug,
            offen: Vec::new(),
            offen_bis: 0,
            gefunden: Vec::new(),
            zuege: 0,
            laeuft: true,
        }
    }

    pub fn paare(&self) -> usize {
        self.karten.len() / KARTEN_JE_PAAR
    }

    pub fn fertig(&self) -> bool {
        self.gefunden.len() >= self.paare()
    }

    /// Partei, die gerade dran ist.
    pub fn dran(&self) -> Option<&Partei> {
        self.parteien.get(self.am_zug)
    }

    /// Kennung der Partei, die das Zeichen gefunden hat.
    pub fn gefunden_von(&self, zeichen: usize) -> Option<i64> {
        self.gefunden.iter().find(|f| f.zeichen == zeichen).map(|f| f.partei)
    }

    /// Zwei nicht passende Karten liegen offen und warten aufs Zudecken.
    pub fn wartet(&self) -> bool {
        self.offen.len() >= KARTEN_JE_PAAR
    }

    fn weiter(&mut self) {
        self.offen.clear();
        self.offen_bis = 0;
        let n = self.parteien.len();
        if let Some(schritt) = (1..=n).find(|s| !self.parteien[(self.am_zug + s) % n].weg) {
            self.am_zug = (self.am_zug + schritt) % n;
        }
    }

    /// Deckt abgelaufene Karten wieder zu; danach ist die naechste Partei dran.
    pub fn aktualisieren(&mut self, jetzt: i64) {
        if self.laeuft && self.wartet() && jetzt >= self.offen_bis {
            self.weiter();
        }
    }

    /// Deckt eine Karte fuer `partei` auf. `sichtbar_ms`: wie lange zwei falsche Karten offen bleiben.
    pub fn aufdecken(
        &mut self,
        partei: i64,
        karte: usize,
        von: Option<&str>,
        jetzt: i64,
        sichtbar_ms: i64,
    ) -> Result<Zug, String> {
        self.aktualisieren(jetzt);
        if !self.laeuft {
            return Err("Es läuft keine Runde.".into());
        }
        if self.wartet() {
            return Err("Die beiden Karten werden gleich wieder verdeckt.".into());
        }
        match self.dran() {
            Some(p) if p.id == partei => {}
            Some(p) => return Err(format!("Gerade ist {} am Zug.", p.name)),
            None => return Err("Es spielt niemand mit.".into()),
        }
        let k = *self.karten.get(karte).ok_or("Diese Karte gibt es nicht.")?;
        if self.offen.contains(&karte) || self.gefunden_von(k.zeichen).is_some() {
            return Err("Diese Karte liegt schon offen.".into());
        }
        self.offen.push(karte);
        if !self.wartet() {
            return Ok(Zug::ErsteKarte);
        }
        self.zuege += 1;
        if self.karten[self.offen[0]].zeichen != k.zeichen {
            self.offen_bis = jetzt + sichtbar_ms;
            return Ok(Zug::Daneben);
        }
        self.offen.clear();
        self.gefunden.push(Fund { zeichen: k.zeichen, partei, von: von.map(String::from) });
        self.parteien[self.am_zug].paare += 1;
        if self.fertig() {
            self.laeuft = false;
        }
        Ok(Zug::Paar)
    }

    /// Zug abgeben: offene Karten zudecken, die naechste Partei ist dran.
    pub fn abgeben(&mut self) -> Result<(), String> {
        if !self.laeuft {
            return Err("Es läuft keine Runde.".into());
        }
        self.weiter();
        Ok(())
    }

    /// Partei aus der laufenden Runde nehmen. Ist niemand mehr uebrig, endet die Runde.
    pub fn entfernen(&mut self, partei: i64) {
        let Some(i) = self.parteien.iter().position(|p| p.id == partei) else { return };
        self.parteien[i].weg = true;
        if !self.laeuft {
            return;
        }
        if self.parteien.iter().all(|p| p.weg) {
            self.offen.clear();
            self.laeuft = false;
        } else if i == self.am_zug {
            self.weiter();
        }
    }

    /// Kennungen der Gewinner einer vollstaendig gespielten Runde (leer = noch keine).
    pub fn sieger(&self) -> Vec<i64> {
        let meiste = self.parteien.iter().map(|p| p.paare).max().unwrap_or(0);
        if !self.fertig() || meiste == 0 {
            return Vec::new();
        }
        self.parteien.iter().filter(|p| p.paare == meiste).map(|p| p.id).collect()
    }
}

/// Wer die naechste Runde beginnt: die Partei nach dem letzten Beginner, sonst Zufall.
pub fn naechster_beginner(parteien: &[Partei], letzter: Option<i64>, zufall: u32) -> usize {
    if parteien.is_empty() {
        return 0;
    }
    match letzter.and_then(|id| parteien.iter().position(|p| p.id == id)) {
        Some(i) => (i + 1) % parteien.len(),
        None => zufall as usize % parteien.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: i64 = 5000;

    fn partie(paare: usize, spieler: usize) -> Partie {
        let zeichen: Vec<usize> = (0..paare).map(|i| i + 10).collect();
        let parteien = (0..spieler).map(|i| Partei::neu(i as i64 + 1, format!("P{}", i + 1))).collect();
        Partie::neu(&zeichen, parteien, false, 0, &mut Zufall::new(3))
    }

    /// Beide Karten des Paares `n`.
    fn paar(p: &Partie, n: usize) -> [usize; 2] {
        let lage: Vec<usize> = (0..p.karten.len()).filter(|&i| p.karten[i].zeichen == n + 10).collect();
        [lage[0], lage[1]]
    }

    #[test]
    fn jedes_zeichen_hat_zwei_verschiedene_seiten() {
        let p = partie(6, 2);
        assert_eq!((p.karten.len(), p.paare()), (12, 6));
        for n in 0..6 {
            let [a, b] = paar(&p, n);
            assert_ne!(p.karten[a].seite, p.karten[b].seite);
        }
        assert!(
            p.karten.windows(2).any(|w| w[0].zeichen != w[1].zeichen && w[0].seite == w[1].seite),
            "gemischt"
        );
    }

    #[test]
    fn paar_gefunden_noch_einmal_dran() {
        let mut p = partie(3, 2);
        let [a, b] = paar(&p, 0);
        assert_eq!(p.aufdecken(1, a, Some("Anna"), 0, MS), Ok(Zug::ErsteKarte));
        assert!(p.aufdecken(1, a, None, 0, MS).is_err(), "dieselbe Karte ist kein Paar");
        assert!(p.aufdecken(2, b, None, 0, MS).is_err(), "nicht am Zug");
        assert_eq!(p.aufdecken(1, b, Some("Anna"), 0, MS), Ok(Zug::Paar));
        assert_eq!((p.dran().unwrap().id, p.parteien[0].paare, p.zuege), (1, 1, 1));
        assert_eq!(p.gefunden[0].von.as_deref(), Some("Anna"));
        assert!(p.aufdecken(1, a, None, 0, MS).is_err(), "gefundene Karte bleibt offen");
        assert!(p.aufdecken(1, 99, None, 0, MS).is_err());
    }

    #[test]
    fn daneben_bleibt_kurz_offen_dann_naechster() {
        let mut p = partie(3, 2);
        let ([a, _], [b, _]) = (paar(&p, 0), paar(&p, 1));
        p.aufdecken(1, a, None, 100, MS).unwrap();
        assert_eq!(p.aufdecken(1, b, None, 100, MS), Ok(Zug::Daneben));
        assert!(p.aufdecken(2, a, None, 100 + MS - 1, MS).is_err(), "erst zudecken");
        assert_eq!(p.offen, vec![a, b]);
        p.aktualisieren(100 + MS);
        assert_eq!((p.offen.len(), p.dran().unwrap().id), (0, 2));
        assert_eq!(p.aufdecken(2, a, None, 100 + MS, MS), Ok(Zug::ErsteKarte));
        p.abgeben().unwrap();
        assert_eq!((p.offen.len(), p.dran().unwrap().id), (0, 1), "abgeben deckt zu und wechselt");
    }

    #[test]
    fn alle_paare_gefunden_beendet_die_runde() {
        let mut p = partie(3, 2);
        for n in 0..2 {
            for k in paar(&p, n) {
                p.aufdecken(1, k, None, 0, MS).unwrap();
            }
        }
        assert!(p.sieger().is_empty(), "noch nicht fertig");
        p.abgeben().unwrap();
        for k in paar(&p, 2) {
            p.aufdecken(2, k, None, 0, MS).unwrap();
        }
        assert!(!p.laeuft && p.fertig());
        assert_eq!(p.sieger(), vec![1]);
        p.parteien[1].paare = 2;
        assert_eq!(p.sieger(), vec![1, 2], "Gleichstand: beide");
        assert!(p.abgeben().is_err());
    }

    #[test]
    fn entfernte_kommen_nicht_mehr_dran() {
        let mut p = partie(3, 3);
        p.aufdecken(1, 0, None, 0, MS).unwrap();
        p.entfernen(1);
        assert_eq!((p.dran().unwrap().id, p.offen.len()), (2, 0), "offene Karte wieder verdeckt");
        p.entfernen(3);
        p.abgeben().unwrap();
        assert_eq!(p.dran().unwrap().id, 2, "nur noch einer uebrig");
        p.entfernen(2);
        assert!(!p.laeuft);
    }

    #[test]
    fn beginner_wechselt_reihum() {
        let l = partie(2, 3).parteien;
        assert_eq!(naechster_beginner(&l, Some(1), 0), 1);
        assert_eq!(naechster_beginner(&l, Some(3), 0), 0);
        assert_eq!(naechster_beginner(&l, Some(9), 4), 1, "unbekannt: Zufall");
        assert_eq!(naechster_beginner(&l, None, 5), 2);
    }
}
