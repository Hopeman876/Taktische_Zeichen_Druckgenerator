//! Gemeinsamer Zustand beider Server (Druckgenerator und Spiele-Server).
//!
//! Beide Server nutzen ihn unveraendert (auch die Live-Staende des Online-Bingos).

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use tokio::sync::broadcast;
use tz_core::fonts::Fonts;
use tz_core::job::GrafikCache;

use crate::bingo::Staende;
use crate::db::Db;
use crate::konfig::Konfig;
use crate::zugang::Fehlversuche;

/// Gepufferte Fortschrittsmeldungen je Empfaenger (aeltere werden uebersprungen).
const FORTSCHRITT_PUFFER: usize = 64;

pub struct Basis {
    pub konfig: Konfig,
    pub db: Db,
    fonts: OnceLock<Fonts>,
    pub cache: Arc<GrafikCache>,
    /// Abbruch des laufenden Exports. Gilt fuer alle angemeldeten Nutzer gemeinsam.
    pub abbruch: Arc<AtomicBool>,
    /// Fortschritt der Exporte als JSON (Server-Sent Events).
    pub fortschritt: broadcast::Sender<String>,
    pub fehlversuche: Fehlversuche,
    /// Aenderungsstaende der Online-Bingo-Sitzungen (Live-Abfragen).
    pub bingo: Staende,
}

pub type Geteilt = Arc<Basis>;

impl Basis {
    pub fn new(konfig: Konfig, db: Db) -> Self {
        Self {
            konfig,
            db,
            fonts: OnceLock::new(),
            cache: Arc::new(GrafikCache::new()),
            abbruch: Arc::new(AtomicBool::new(false)),
            fortschritt: broadcast::channel(FORTSCHRITT_PUFFER).0,
            fehlversuche: Fehlversuche::default(),
            bingo: Staende::default(),
        }
    }

    /// Schriften des Systems plus `SCHRIFTEN_DIR` (beim ersten Aufruf geladen).
    pub fn fonts(&self) -> Fonts {
        self.fonts.get_or_init(|| Fonts::system_mit_ordner(&self.konfig.schriften)).clone()
    }
}
