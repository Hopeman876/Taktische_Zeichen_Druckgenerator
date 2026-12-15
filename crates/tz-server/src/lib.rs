//! Gemeinsame Bausteine der Server: Druckgenerator im Browser (`tz-web`) und Spiele-Server
//! (`tz-spiele`). Konfiguration aus Umgebungsvariablen, Anmeldung mit Zugangscode, SQLite,
//! Befehle der Oberflaeche, Downloads, Sicherheits-Header, Healthcheck und Selbsttest.

pub mod basis;
pub mod befehle;
pub mod bingo;
pub mod dateien;
pub mod db;
pub mod db_bingo;
pub mod konfig;
pub mod selbsttest;
pub mod server;
pub mod zugang;

pub use basis::{Basis, Geteilt};
