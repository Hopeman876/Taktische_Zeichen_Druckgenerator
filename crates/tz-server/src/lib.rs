//! Gemeinsame Bausteine der Server: Druckgenerator im Browser (`tz-web`) und Spiele-Server
//! (`tz-spiele`). Konfiguration aus Umgebungsvariablen, Anmeldung mit Zugangscode, SQLite,
//! Befehle der Oberflaeche, Downloads, Sicherheits-Header, Healthcheck, Selbsttest und
//! Datensicherung.

pub mod ablage;
pub mod basis;
pub mod befehle;
pub mod bingo;
pub mod dateien;
pub mod db;
pub mod db_bingo;
pub mod db_memory;
pub mod db_schiffe;
pub mod konfig;
pub mod memory;
pub mod paarbilder;
pub mod partie;
pub mod projekte;
pub mod schiffe;
pub mod selbsttest;
pub mod server;
pub mod sets;
pub mod sicherung;
pub mod uebersichten;
pub mod zugang;

pub use basis::{Basis, Geteilt};
