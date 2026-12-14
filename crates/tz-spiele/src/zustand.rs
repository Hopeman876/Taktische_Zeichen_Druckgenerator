//! Zustand des Spiele-Servers: gemeinsame Basis plus Live-Staende der Online-Spiele.

use std::ops::Deref;
use std::sync::Arc;

use tz_server::Basis;

use crate::bingo::Staende;

pub struct Zustand {
    pub basis: tz_server::Geteilt,
    /// Aenderungsstaende der Online-Bingo-Sitzungen (Live-Abfragen).
    pub bingo: Staende,
}

pub type Geteilt = Arc<Zustand>;

impl Deref for Zustand {
    type Target = Basis;

    fn deref(&self) -> &Basis {
        &self.basis
    }
}
