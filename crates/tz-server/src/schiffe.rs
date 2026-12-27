//! Online-Schiffe-versenken: zwei Teams, eine Spielleitung, ein gemeinsames Blatt.
//!
//! - Spielsitzung, Zeichen, Teilnehmer, Teilnahme-Link, Uebersicht und Aufraeumen teilt sich das
//!   Spiel mit dem Online-Bingo (Tabellen `bingo_*`, Spalte `spielart = 'schiffe'`). Leitung und
//!   Teams nutzen dieselben Header-Tokens; das Geraete-Cookie ist ein eigenes.
//! - Ablauf: Das Team am Zug waehlt ein Feld. Die Leitung sieht das Zeichen (Name eingeklappt,
//!   Beamer), das andere Team bekommt es ohne Namen eingeblendet und benennt es. Die Leitung
//!   entscheidet: richtig benannt = **abgewehrt**, sonst **Treffer** fuer das waehlende Team.
//!   Danach ist das andere Team dran. Wer zuerst das Ziel an Treffern erreicht, gewinnt die Runde;
//!   sind alle Felder gewaehlt, gewinnt das Team mit mehr Treffern (sonst unentschieden).
//! - Die erste Runde beginnt ein zufaelliges Team, danach der Verlierer (bei Gleichstand das
//!   Team, das zuletzt nicht begonnen hat). Jede Runde zieht neue Zeichen aus dem Vorrat der
//!   Sitzung, bevorzugt solche, die noch nicht dran waren.
//! - Teams sehen die Namen der Zeichen erst nach Rundenende (Historie), die Leitung immer.

use std::collections::HashSet;
use std::net::SocketAddr;

use axum::extract::{ConnectInfo, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tz_core::bingo::Zufall;
use tz_core::config::grenzen;
use tz_core::spiel::{spaltenname, SpielZeichen};

use crate::basis::Geteilt;
use crate::bingo::{
    bezeichnung_pruefen, fehler, geaendert, geraet_cookie_mit, geraet_mit, intern, leitung_fuer,
    name_pruefen, neue_kennung, nicht_beigetreten, nicht_gefunden, ok, qr_antwort, sitzung_loeschen,
    sitzung_speichern, teilnahme_fuer, teilnahme_token, zeichen_rendern, zufallszahl, Ergebnis, QrAnfrage,
    StandAbfrage, ZeichenZeile, MAX_TEILNEHMER,
};
use crate::db_bingo::{BingoDb, Geraet, Sitzung, Teilnehmer};
use crate::db_schiffe::{Einstellungen, SchiffeDb, SchiffeRunde, Schuss};
use crate::zugang::{self, hash_hex, jetzt, neues_token};

/// Spielart in der gemeinsamen Sitzungstabelle.
pub const SPIELART: &str = "schiffe";
const GERAET_COOKIE: &str = "tzdg_schiffe";
const COOKIE_PFAD: &str = "/api/schiffe";
/// Zeilen des Blatts, wenn nichts anderes eingestellt ist (8 x 4 = 32 wie beim Druck).
pub const STANDARD_ZEILEN: usize = 4;
pub const ZEILEN_MAX: usize = 8;
/// Kleinstes Blatt: jedes Team soll mindestens zweimal waehlen koennen.
pub const MIN_FELDER: usize = 4;
/// Treffer zum Sieg, wenn beim Anlegen nichts angegeben ist.
pub const STANDARD_ZIEL: usize = 5;
const MAX_TEAMNAME: usize = 30;
pub(crate) const STANDARD_TEAMS: [&str; 2] = ["Team 1", "Team 2"];
const ANZAHL_TEAMS: u8 = 2;

/// Einstellungen, Runden und Schuesse; Teams als Spalte der gemeinsamen Teilnehmer-Tabelle.
pub const SCHEMA: &str = "ALTER TABLE bingo_teilnehmer ADD COLUMN team INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE schiffe_sitzung (
        sitzung_id TEXT PRIMARY KEY REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        team1      TEXT NOT NULL,
        team2      TEXT NOT NULL,
        ziel       INTEGER NOT NULL,
        spalten    INTEGER NOT NULL,
        zeilen     INTEGER NOT NULL,
        siege1     INTEGER NOT NULL DEFAULT 0,
        siege2     INTEGER NOT NULL DEFAULT 0,
        benutzt    TEXT NOT NULL DEFAULT '[]',
        naechster  INTEGER
    );
    CREATE TABLE schiffe_runde (
        id         INTEGER PRIMARY KEY,
        sitzung_id TEXT NOT NULL REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        nr         INTEGER NOT NULL,
        spalten    INTEGER NOT NULL,
        zeilen     INTEGER NOT NULL,
        ziel       INTEGER NOT NULL,
        felder     TEXT NOT NULL,
        beginner   INTEGER NOT NULL,
        laeuft     INTEGER NOT NULL DEFAULT 1,
        sieger     INTEGER
    );
    CREATE INDEX schiffe_runde_sitzung ON schiffe_runde(sitzung_id, nr);
    CREATE TABLE schiffe_schuss (
        id       INTEGER PRIMARY KEY,
        runde_id INTEGER NOT NULL REFERENCES schiffe_runde(id) ON DELETE CASCADE,
        team     INTEGER NOT NULL,
        feld     INTEGER NOT NULL,
        treffer  INTEGER,
        UNIQUE (runde_id, feld)
    );";

/// Migration: wer im Team das Feld gewaehlt hat (Name zum Zeitpunkt der Wahl, bleibt auch nach
/// dem Entfernen des Mitglieds lesbar; leer = stellvertretend von der Leitung).
pub const SCHUETZE_SCHEMA: &str = "ALTER TABLE schiffe_schuss ADD COLUMN von TEXT;";

// --- Spielregeln (ohne Datenbank, getestet) --------------------------------------------------

/// Wie eine Runde ausgegangen ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Ende {
    Sieg { team: u8 },
    Unentschieden,
}

/// Stand einer Runde, berechnet aus ihren Schuessen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stand {
    pub treffer: [usize; 2],
    /// Team, das als naechstes waehlt (bzw. dessen Feld gerade offen ist).
    pub am_zug: u8,
    /// Gewaehltes Feld, ueber das die Leitung noch nicht entschieden hat.
    pub offen: Option<Schuss>,
    /// Ergebnis nach den Regeln (`None` = Runde laeuft noch).
    pub ende: Option<Ende>,
}

fn anderes(team: u8) -> u8 {
    1 - team.min(1)
}

/// Wertet die Schuesse einer Runde aus. Die Teams wechseln sich nach jeder Entscheidung ab.
pub fn auswerten(beginner: u8, ziel: usize, felder: usize, schuesse: &[Schuss]) -> Stand {
    let mut treffer = [0usize; 2];
    let mut entschieden = 0usize;
    let mut ende = None;
    let mut offen = None;
    for s in schuesse {
        match s.treffer {
            None => offen = Some(s.clone()),
            Some(t) => {
                entschieden += 1;
                let i = usize::from(s.team.min(1));
                if t {
                    treffer[i] += 1;
                    if ende.is_none() && treffer[i] >= ziel.max(1) {
                        ende = Some(Ende::Sieg { team: s.team.min(1) });
                    }
                }
            }
        }
    }
    if ende.is_none() && entschieden >= felder {
        ende = Some(match treffer[0].cmp(&treffer[1]) {
            std::cmp::Ordering::Greater => Ende::Sieg { team: 0 },
            std::cmp::Ordering::Less => Ende::Sieg { team: 1 },
            std::cmp::Ordering::Equal => Ende::Unentschieden,
        });
    }
    let am_zug = if entschieden.is_multiple_of(2) { beginner.min(1) } else { anderes(beginner) };
    Stand { treffer, am_zug, offen, ende }
}

/// Waehlt `anzahl` Zeichen aus dem Vorrat (`0..vorrat`) in zufaelliger Anordnung. Zeichen, die
/// noch nicht dran waren, kommen zuerst; reichen sie nicht, beginnt ein neuer Durchgang.
/// Liefert die Auswahl und die neue Liste der benutzten Zeichen.
pub fn zeichen_waehlen(
    vorrat: usize,
    benutzt: &[usize],
    anzahl: usize,
    zufall: &mut Zufall,
) -> (Vec<usize>, Vec<usize>) {
    let schon: HashSet<usize> = benutzt.iter().copied().filter(|&n| n < vorrat).collect();
    let mut frei: Vec<usize> = (0..vorrat).filter(|n| !schon.contains(n)).collect();
    zufall.mische(&mut frei);
    let (mut wahl, neu_benutzt) = if frei.len() >= anzahl {
        let wahl: Vec<usize> = frei[..anzahl].to_vec();
        let mut neu: Vec<usize> = schon.into_iter().chain(wahl.iter().copied()).collect();
        neu.sort_unstable();
        (wahl, neu)
    } else {
        let mut rest: Vec<usize> = schon.into_iter().collect();
        rest.sort_unstable();
        zufall.mische(&mut rest);
        let fehlend = anzahl.saturating_sub(frei.len()).min(rest.len());
        let wahl: Vec<usize> = frei.into_iter().chain(rest.into_iter().take(fehlend)).collect();
        let mut neu = wahl.clone();
        neu.sort_unstable();
        (wahl, neu)
    };
    zufall.mische(&mut wahl);
    (wahl, neu_benutzt)
}

/// Lage eines Feldes wie auf dem Blatt, z. B. „A4“ (Spalte als Buchstabe, Zeile ab 1).
pub fn lage(feld: usize, spalten: usize) -> String {
    let spalten = spalten.max(1);
    format!("{}{}", spaltenname(feld % spalten), feld / spalten + 1)
}

// --- Hilfen ---------------------------------------------------------------------------------

fn leitung(z: &Geteilt, headers: &HeaderMap) -> Ergebnis<(Sitzung, String)> {
    leitung_fuer(z, headers, SPIELART)
}

fn teilnahme(z: &Geteilt, headers: &HeaderMap) -> Ergebnis<Sitzung> {
    teilnahme_fuer(z, headers, SPIELART)
}

fn geraet(z: &Geteilt, headers: &HeaderMap, sitzung: &Sitzung) -> Ergebnis<Option<Geraet>> {
    geraet_mit(z, headers, sitzung, GERAET_COOKIE)
}

fn mitglied(z: &Geteilt, headers: &HeaderMap, sitzung: &Sitzung) -> Ergebnis<Teilnehmer> {
    match geraet(z, headers, sitzung)? {
        Some(Geraet::Teilnehmer(t)) => Ok(t),
        _ => Err(nicht_beigetreten()),
    }
}

fn einstellungen(z: &Geteilt, s: &Sitzung) -> Ergebnis<Einstellungen> {
    z.db.schiffe_einstellungen(&s.id).map_err(intern)?.ok_or_else(nicht_gefunden)
}

pub(crate) fn team_pruefen(team: u8) -> Ergebnis<u8> {
    if team < ANZAHL_TEAMS {
        Ok(team)
    } else {
        Err(fehler(StatusCode::BAD_REQUEST, "Unbekanntes Team."))
    }
}

pub(crate) fn teamname_pruefen(name: &str) -> Ergebnis<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let laenge = name.chars().count();
    if laenge == 0 {
        Err(fehler(StatusCode::BAD_REQUEST, "Bitte für beide Teams einen Namen eingeben."))
    } else if laenge > MAX_TEAMNAME {
        Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Ein Teamname darf höchstens {MAX_TEAMNAME} Zeichen lang sein."),
        ))
    } else if name.chars().any(char::is_control) {
        Err(fehler(StatusCode::BAD_REQUEST, "Der Teamname enthält unzulässige Zeichen."))
    } else {
        Ok(name)
    }
}

/// Blattgroesse und Ziel pruefen (Spalten wie beim gedruckten Spiel).
fn blatt_pruefen(spalten: usize, zeilen: usize, ziel: usize) -> Ergebnis<usize> {
    let (smin, smax) = grenzen::QUIZ_SPALTEN;
    if !(smin as usize..=smax as usize).contains(&spalten) {
        return Err(fehler(StatusCode::BAD_REQUEST, format!("Spalten {smin} bis {smax}.")));
    }
    if !(1..=ZEILEN_MAX).contains(&zeilen) {
        return Err(fehler(StatusCode::BAD_REQUEST, format!("Zeilen 1 bis {ZEILEN_MAX}.")));
    }
    let felder = spalten * zeilen;
    if felder < MIN_FELDER {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Das Blatt braucht mindestens {MIN_FELDER} Felder."),
        ));
    }
    let max_ziel = felder / 2;
    if !(1..=max_ziel).contains(&ziel) {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Bei {felder} Feldern sind 1 bis {max_ziel} Treffer zum Sieg möglich."),
        ));
    }
    Ok(felder)
}

fn laufende_runde(z: &Geteilt, s: &Sitzung) -> Ergebnis<SchiffeRunde> {
    z.db.schiffe_runde_aktuell(&s.id)
        .map_err(intern)?
        .filter(|r| r.laeuft)
        .ok_or_else(|| fehler(StatusCode::CONFLICT, "Es läuft keine Runde."))
}

fn stand_von(r: &SchiffeRunde, schuesse: &[Schuss]) -> Stand {
    auswerten(r.beginner, r.ziel, r.felder.len(), schuesse)
}

// --- Anlegen (mit Zugangscode) --------------------------------------------------------------

#[derive(Deserialize)]
pub struct NeueSitzung {
    zeichen: Vec<SpielZeichen>,
    #[serde(default)]
    bezeichnung: String,
    #[serde(default = "standard_ziel")]
    ziel: usize,
    /// Spalten des Blatts (wie beim gedruckten Spiel); Zeilen: [`STANDARD_ZEILEN`].
    spalten: usize,
}

fn standard_ziel() -> usize {
    STANDARD_ZIEL
}

/// `POST /api/schiffe/sitzung`: Spielsitzung anlegen; liefert Leitungs-Token und Kennung.
pub async fn anlegen(State(z): State<Geteilt>, Json(a): Json<NeueSitzung>) -> Ergebnis<Response> {
    let bezeichnung = bezeichnung_pruefen(&a.bezeichnung)?;
    blatt_pruefen(a.spalten, STANDARD_ZEILEN, a.ziel)?;
    if a.zeichen.len() < MIN_FELDER {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Bitte mindestens {MIN_FELDER} Zeichen auswählen."),
        ));
    }
    let zeichen = zeichen_rendern(&z, a.zeichen).await?;
    let (id, leitung) = neue_kennung()?;
    let sitzung = Sitzung { id, spielart: SPIELART.into(), modus: String::new(), bezeichnung };
    sitzung_speichern(&z, &sitzung, &leitung, &zeichen)?;
    let e = Einstellungen {
        teams: STANDARD_TEAMS.map(String::from),
        ziel: a.ziel,
        spalten: a.spalten,
        zeilen: STANDARD_ZEILEN,
        siege: [0, 0],
        benutzt: Vec::new(),
        naechster: None,
    };
    if let Err(e) = z.db.schiffe_einstellungen_anlegen(&sitzung.id, &e) {
        // Ohne Einstellungen ist die Sitzung nicht spielbar: gleich wieder entfernen
        let _ = sitzung_loeschen(&z, &sitzung.id);
        return Err(intern(e));
    }
    log::info!("Schiffe-versenken-Spielsitzung angelegt ({} Zeichen)", zeichen.len());
    Ok(Json(serde_json::json!({ "leitung": leitung, "id": sitzung.id })).into_response())
}

// --- Ansichten -------------------------------------------------------------------------------

#[derive(Serialize)]
struct SchussZeile {
    id: i64,
    /// Team, das das Feld gewaehlt hat.
    team: u8,
    feld: usize,
    lage: String,
    zeichen: usize,
    treffer: Option<bool>,
    /// Wer im Team gewaehlt hat (`None` = die Spielleitung).
    von: Option<String>,
    /// Name des Zeichens (Teams: erst nach Rundenende).
    name: Option<String>,
}

#[derive(Serialize)]
struct RundeZeile {
    nr: i64,
    spalten: usize,
    zeilen: usize,
    ziel: usize,
    /// Zeichen-Nummer je Feld, zeilenweise.
    felder: Vec<usize>,
    laeuft: bool,
    beginner: u8,
    am_zug: u8,
    treffer: [usize; 2],
    ende: Option<Ende>,
    /// Entschiedene Felder in Reihenfolge (Historie).
    schuesse: Vec<SchussZeile>,
    /// Gewaehltes Feld, ueber das noch nicht entschieden ist.
    offen: Option<SchussZeile>,
}

fn runde_zeile(z: &Geteilt, s: &Sitzung, r: SchiffeRunde, namen_zeigen: bool) -> Result<RundeZeile, String> {
    let schuesse = z.db.schiffe_schuesse(r.id)?;
    let stand = stand_von(&r, &schuesse);
    let namen = if namen_zeigen || !r.laeuft { z.db.bingo_zeichen_namen(&s.id)? } else { Vec::new() };
    let zeile = |sch: &Schuss| {
        let zeichen = r.felder.get(sch.feld).copied().unwrap_or_default();
        SchussZeile {
            id: sch.id,
            team: sch.team,
            feld: sch.feld,
            lage: lage(sch.feld, r.spalten),
            zeichen,
            treffer: sch.treffer,
            von: sch.von.clone(),
            name: namen.get(zeichen).cloned(),
        }
    };
    Ok(RundeZeile {
        offen: stand.offen.as_ref().map(zeile),
        schuesse: schuesse.iter().filter(|s| s.treffer.is_some()).map(zeile).collect(),
        nr: r.nr,
        spalten: r.spalten,
        zeilen: r.zeilen,
        ziel: r.ziel,
        laeuft: r.laeuft,
        beginner: r.beginner,
        am_zug: stand.am_zug,
        treffer: stand.treffer,
        ende: if r.laeuft { None } else { stand.ende },
        felder: r.felder,
    })
}

#[derive(Serialize)]
struct MitgliedZeile {
    id: i64,
    name: String,
    /// Ein anderes Geraet moechte diesen Namen uebernehmen.
    uebernahme: bool,
}

#[derive(Serialize)]
struct TeamZeile {
    name: String,
    siege: usize,
    mitglieder: Vec<MitgliedZeile>,
}

#[derive(Serialize)]
struct BlattEinstellungen {
    spalten: usize,
    zeilen: usize,
    ziel: usize,
}

#[derive(Serialize)]
pub struct LeitungAnsicht {
    stand: u64,
    id: String,
    bezeichnung: String,
    teilnahme: String,
    teams: Vec<TeamZeile>,
    runde: Option<RundeZeile>,
    /// Vorgaben fuer die naechste Runde.
    einstellungen: BlattEinstellungen,
    /// Zeichen im Vorrat der Sitzung.
    anzahl_zeichen: usize,
    max_teilnehmer: usize,
    app_url: Option<String>,
}

fn teams_zeilen(e: &Einstellungen, teilnehmer: Vec<Teilnehmer>) -> Vec<TeamZeile> {
    let mut teams: Vec<TeamZeile> = e
        .teams
        .iter()
        .zip(e.siege)
        .map(|(name, siege)| TeamZeile { name: name.clone(), siege, mitglieder: Vec::new() })
        .collect();
    for t in teilnehmer {
        if let Some(team) = teams.get_mut(usize::from(t.team)) {
            team.mitglieder.push(MitgliedZeile { id: t.id, name: t.name, uebernahme: t.uebernahme });
        }
    }
    teams
}

fn leitung_ansicht(z: &Geteilt, s: &Sitzung, token: &str, stand: u64) -> Result<LeitungAnsicht, String> {
    let e = z.db.schiffe_einstellungen(&s.id)?.ok_or("Einstellungen fehlen")?;
    let runde = match z.db.schiffe_runde_aktuell(&s.id)? {
        Some(r) => Some(runde_zeile(z, s, r, true)?),
        None => None,
    };
    Ok(LeitungAnsicht {
        stand,
        id: s.id.clone(),
        bezeichnung: s.bezeichnung.clone(),
        teilnahme: teilnahme_token(token),
        teams: teams_zeilen(&e, z.db.teilnehmer_liste(&s.id)?),
        runde,
        einstellungen: BlattEinstellungen { spalten: e.spalten, zeilen: e.zeilen, ziel: e.ziel },
        anzahl_zeichen: z.db.bingo_zeichen_namen(&s.id)?.len(),
        max_teilnehmer: MAX_TEILNEHMER,
        app_url: z.konfig.app_url.clone(),
    })
}

/// `GET /api/schiffe/leitung?stand=n`
pub async fn leitung_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<LeitungAnsicht>> {
    let (s, token) = leitung(&z, &headers)?;
    if q.stand.is_none() {
        z.db.bingo_leitung_nachtragen(&s.id, &token).map_err(intern)?;
    }
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    // Nach dem Warten neu lesen: die Sitzung kann inzwischen beendet sein
    let (s, token) = leitung(&z, &headers)?;
    leitung_ansicht(&z, &s, &token, stand).map(Json).map_err(intern)
}

/// `GET /api/schiffe/leitung/zeichen`: alle Zeichen mit Namen und Bild.
pub async fn leitung_zeichen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
) -> Ergebnis<Json<Vec<ZeichenZeile>>> {
    let (s, _) = leitung(&z, &headers)?;
    let liste = z.db.bingo_zeichen(&s.id).map_err(intern)?;
    Ok(Json(liste.into_iter().map(|(nr, name, bild)| ZeichenZeile { nr, name: Some(name), bild }).collect()))
}

/// `POST /api/schiffe/leitung/qr`: QR-Code (SVG) fuer den Teilnahme-Link.
pub async fn leitung_qr(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(a): Json<QrAnfrage>,
) -> Ergebnis<Response> {
    leitung(&z, &headers)?;
    qr_antwort(&a)
}

#[derive(Serialize)]
struct Ich {
    name: String,
    team: u8,
    /// `aktiv` oder `uebernahme` (wartet auf die Leitung).
    status: &'static str,
}

#[derive(Serialize)]
struct TeamKurz {
    name: String,
    siege: usize,
    mitglieder: usize,
}

#[derive(Serialize)]
pub struct TeamAnsicht {
    stand: u64,
    ich: Option<Ich>,
    teams: Vec<TeamKurz>,
    runde_laeuft: bool,
    runde: Option<RundeZeile>,
}

fn team_ansicht(z: &Geteilt, s: &Sitzung, headers: &HeaderMap, stand: u64) -> Ergebnis<TeamAnsicht> {
    let e = einstellungen(z, s)?;
    let teilnehmer = z.db.teilnehmer_liste(&s.id).map_err(intern)?;
    let teams = teams_zeilen(&e, teilnehmer)
        .into_iter()
        .map(|t| TeamKurz { name: t.name, siege: t.siege, mitglieder: t.mitglieder.len() })
        .collect();
    let geraet = geraet(z, headers, s)?;
    let ich = geraet.as_ref().map(|g| match g {
        Geraet::Teilnehmer(t) => Ich { name: t.name.clone(), team: t.team, status: "aktiv" },
        Geraet::WartetAufUebernahme(t) => Ich { name: t.name.clone(), team: t.team, status: "uebernahme" },
    });
    let runde = z.db.schiffe_runde_aktuell(&s.id).map_err(intern)?;
    let runde_laeuft = runde.as_ref().is_some_and(|r| r.laeuft);
    let runde = match (geraet, runde) {
        (Some(Geraet::Teilnehmer(_)), Some(r)) => Some(runde_zeile(z, s, r, false).map_err(intern)?),
        _ => None,
    };
    Ok(TeamAnsicht { stand, ich, teams, runde_laeuft, runde })
}

/// `GET /api/schiffe/team?stand=n`
pub async fn team_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<TeamAnsicht>> {
    let s = teilnahme(&z, &headers)?;
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    let s = teilnahme(&z, &headers)?;
    team_ansicht(&z, &s, &headers, stand).map(Json)
}

/// `GET /api/schiffe/team/bilder`: Bilder der Zeichen ohne Namen. Nur fuer Teammitglieder.
pub async fn team_bilder(State(z): State<Geteilt>, headers: HeaderMap) -> Ergebnis<Json<Vec<ZeichenZeile>>> {
    let s = teilnahme(&z, &headers)?;
    mitglied(&z, &headers, &s)?;
    let liste = z.db.bingo_zeichen(&s.id).map_err(intern)?;
    Ok(Json(liste.into_iter().map(|(nr, _, bild)| ZeichenZeile { nr, name: None, bild }).collect()))
}

// --- Spielzuege -------------------------------------------------------------------------------

/// Feld fuer `team` waehlen (vom Team selbst oder stellvertretend von der Leitung).
fn schuss_abgeben(z: &Geteilt, s: &Sitzung, team: u8, feld: usize, von: Option<&str>) -> Ergebnis<()> {
    let r = laufende_runde(z, s)?;
    let schuesse = z.db.schiffe_schuesse(r.id).map_err(intern)?;
    let stand = stand_von(&r, &schuesse);
    if stand.offen.is_some() {
        return Err(fehler(
            StatusCode::CONFLICT,
            "Erst entscheidet die Spielleitung über das gewählte Zeichen.",
        ));
    }
    if team != stand.am_zug {
        let e = einstellungen(z, s)?;
        let am_zug = &e.teams[usize::from(stand.am_zug)];
        return Err(fehler(StatusCode::CONFLICT, format!("Gerade ist {am_zug} am Zug.")));
    }
    if feld >= r.felder.len() {
        return Err(fehler(StatusCode::BAD_REQUEST, "Dieses Feld gibt es nicht."));
    }
    if schuesse.iter().any(|sch| sch.feld == feld) {
        return Err(fehler(StatusCode::CONFLICT, "Dieses Feld wurde schon gewählt."));
    }
    if !z.db.schiffe_schiessen(r.id, team, feld, von).map_err(intern)? {
        return Err(fehler(StatusCode::CONFLICT, "Es wurde gerade schon ein Feld gewählt."));
    }
    Ok(())
}

/// Ergebnis der Runde nach einer Entscheidung oder Korrektur neu bestimmen: Siege anpassen,
/// beendete Runde schliessen oder (nach einer Korrektur) wieder oeffnen.
fn ergebnis_aktualisieren(z: &Geteilt, s: &Sitzung, r: &SchiffeRunde) -> Ergebnis<()> {
    let schuesse = z.db.schiffe_schuesse(r.id).map_err(intern)?;
    let stand = stand_von(r, &schuesse);
    let sieger = match stand.ende {
        Some(Ende::Sieg { team }) => Some(team),
        _ => None,
    };
    let laeuft = stand.ende.is_none();
    if laeuft == r.laeuft && sieger == r.sieger {
        return Ok(());
    }
    let mut e = einstellungen(z, s)?;
    if let Some(t) = r.sieger {
        let i = usize::from(t);
        e.siege[i] = e.siege[i].saturating_sub(1);
    }
    if let Some(t) = sieger {
        e.siege[usize::from(t)] += 1;
    }
    e.naechster = match stand.ende {
        // Der Verlierer beginnt die naechste Runde, bei Gleichstand das andere Team
        Some(Ende::Sieg { team }) => Some(anderes(team)),
        Some(Ende::Unentschieden) => Some(anderes(r.beginner)),
        None => e.naechster,
    };
    z.db.schiffe_runde_ergebnis(&s.id, r.id, laeuft, sieger, e.siege, e.naechster).map_err(intern)?;
    if let Some(t) = sieger {
        log::info!("Schiffe-versenken-Runde {} beendet: Team {} gewinnt", r.nr, t + 1);
    }
    Ok(())
}

/// Letzte Entscheidung umkehren (auch nach dem Rundenende durch diese Entscheidung).
fn korrigieren(z: &Geteilt, s: &Sitzung) -> Ergebnis<()> {
    let r = z.db.schiffe_runde_aktuell(&s.id).map_err(intern)?;
    let Some(r) = r else { return Err(fehler(StatusCode::CONFLICT, "Es gibt noch keine Runde.")) };
    let schuesse = z.db.schiffe_schuesse(r.id).map_err(intern)?;
    let stand = stand_von(&r, &schuesse);
    if stand.offen.is_some() {
        return Err(fehler(StatusCode::CONFLICT, "Bitte zuerst über das gewählte Zeichen entscheiden."));
    }
    if !r.laeuft && stand.ende.is_none() {
        return Err(fehler(StatusCode::CONFLICT, "Die Runde wurde vorzeitig beendet."));
    }
    let Some(letzter) = schuesse.iter().rev().find_map(|sch| sch.treffer.map(|t| (sch.id, t))) else {
        return Err(fehler(StatusCode::CONFLICT, "Es gibt noch keine Entscheidung."));
    };
    z.db.schiffe_schuss_setzen(letzter.0, !letzter.1).map_err(intern)?;
    ergebnis_aktualisieren(z, s, &r)
}

fn runde_starten(z: &Geteilt, s: &Sitzung, spalten: usize, zeilen: usize, ziel: usize) -> Ergebnis<()> {
    let felder = blatt_pruefen(spalten, zeilen, ziel)?;
    let vorherige = z.db.schiffe_runde_aktuell(&s.id).map_err(intern)?;
    if vorherige.as_ref().is_some_and(|r| r.laeuft) {
        return Err(fehler(StatusCode::CONFLICT, "Bitte zuerst die laufende Runde beenden."));
    }
    let vorrat = z.db.bingo_zeichen_namen(&s.id).map_err(intern)?.len();
    if felder > vorrat {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!(
                "{spalten} × {zeilen} Felder brauchen {felder} Zeichen, die Spielsitzung hat nur {vorrat}."
            ),
        ));
    }
    let mut e = einstellungen(z, s)?;
    let (wahl, benutzt) = zeichen_waehlen(vorrat, &e.benutzt, felder, &mut Zufall::new(zufallszahl()?));
    let beginner = match e.naechster {
        Some(t) => t,
        None => u8::from(zufallszahl()? % 2 == 1),
    };
    e.spalten = spalten;
    e.zeilen = zeilen;
    e.ziel = ziel;
    e.benutzt = benutzt;
    z.db.schiffe_einstellungen_speichern(&s.id, &e).map_err(intern)?;
    let runde = SchiffeRunde {
        id: 0,
        nr: vorherige.map_or(1, |r| r.nr + 1),
        spalten,
        zeilen,
        ziel,
        felder: wahl,
        beginner,
        laeuft: true,
        sieger: None,
    };
    z.db.schiffe_runde_anlegen(&s.id, &runde).map_err(intern)?;
    log::info!("Schiffe-versenken-Runde {} gestartet ({spalten} x {zeilen})", runde.nr);
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "aktion", rename_all = "snake_case")]
pub enum Aktion {
    Bezeichnung {
        bezeichnung: String,
    },
    Teams {
        namen: [String; 2],
    },
    Entfernen {
        teilnehmer: i64,
    },
    Uebernahme {
        teilnehmer: i64,
        erlauben: bool,
    },
    /// Teilnehmer in ein anderes Team setzen.
    Team {
        teilnehmer: i64,
        team: u8,
    },
    Starten {
        spalten: usize,
        zeilen: usize,
        ziel: usize,
    },
    /// Feld stellvertretend fuer das Team am Zug waehlen (z. B. Team ohne Geraet).
    Schiessen {
        feld: usize,
    },
    /// `treffer = true`: nicht richtig benannt; `false`: richtig benannt (abgewehrt).
    Entscheiden {
        treffer: bool,
    },
    /// Gewaehltes Feld zuruecknehmen (verklickt).
    Zuruecknehmen,
    /// Letzte Entscheidung umkehren.
    Korrigieren,
    RundeBeenden,
    SitzungBeenden,
}

fn aktion_ausfuehren(z: &Geteilt, s: &Sitzung, a: Aktion) -> Ergebnis<()> {
    match a {
        Aktion::Bezeichnung { bezeichnung } => {
            z.db.bingo_bezeichnung(&s.id, &bezeichnung_pruefen(&bezeichnung)?).map_err(intern)
        }
        Aktion::Teams { namen } => {
            let mut e = einstellungen(z, s)?;
            e.teams = [teamname_pruefen(&namen[0])?, teamname_pruefen(&namen[1])?];
            z.db.schiffe_einstellungen_speichern(&s.id, &e).map_err(intern)
        }
        Aktion::Entfernen { teilnehmer } => {
            z.db.teilnehmer_entfernen(&s.id, teilnehmer).map(|_| ()).map_err(intern)
        }
        Aktion::Uebernahme { teilnehmer, erlauben } => {
            z.db.uebernahme_entscheiden(&s.id, teilnehmer, erlauben).map(|_| ()).map_err(intern)
        }
        Aktion::Team { teilnehmer, team } => {
            z.db.teilnehmer_team(&s.id, teilnehmer, team_pruefen(team)?).map(|_| ()).map_err(intern)
        }
        Aktion::Starten { spalten, zeilen, ziel } => runde_starten(z, s, spalten, zeilen, ziel),
        Aktion::Schiessen { feld } => {
            let r = laufende_runde(z, s)?;
            let schuesse = z.db.schiffe_schuesse(r.id).map_err(intern)?;
            schuss_abgeben(z, s, stand_von(&r, &schuesse).am_zug, feld, None)
        }
        Aktion::Entscheiden { treffer } => {
            let r = laufende_runde(z, s)?;
            if !z.db.schiffe_entscheiden(r.id, treffer).map_err(intern)? {
                return Err(fehler(StatusCode::CONFLICT, "Es ist kein Feld gewählt."));
            }
            ergebnis_aktualisieren(z, s, &r)
        }
        Aktion::Zuruecknehmen => {
            let r = laufende_runde(z, s)?;
            if z.db.schiffe_zuruecknehmen(r.id).map_err(intern)? {
                Ok(())
            } else {
                Err(fehler(StatusCode::CONFLICT, "Es ist kein Feld gewählt."))
            }
        }
        Aktion::Korrigieren => korrigieren(z, s),
        Aktion::RundeBeenden => match z.db.schiffe_runde_aktuell(&s.id).map_err(intern)? {
            Some(r) if r.laeuft => {
                let e = einstellungen(z, s)?;
                let naechster = Some(anderes(r.beginner));
                z.db.schiffe_runde_ergebnis(&s.id, r.id, false, None, e.siege, naechster).map_err(intern)
            }
            _ => Ok(()),
        },
        Aktion::SitzungBeenden => {
            sitzung_loeschen(z, &s.id).map_err(intern)?;
            log::info!("Schiffe-versenken-Spielsitzung beendet und geloescht");
            Ok(())
        }
    }
}

/// `POST /api/schiffe/leitung/aktion`
pub async fn leitung_aktion(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(a): Json<Aktion>,
) -> Ergebnis<Response> {
    let (s, _) = leitung(&z, &headers)?;
    let ende = matches!(a, Aktion::SitzungBeenden);
    aktion_ausfuehren(&z, &s, a)?;
    if !ende {
        geaendert(&z, &s.id);
    }
    Ok(ok())
}

#[derive(Deserialize)]
pub struct Beitritt {
    name: String,
    team: u8,
}

/// `POST /api/schiffe/beitreten`: mit Namen einem Team beitreten oder einen Namen auf diesem
/// Geraet uebernehmen (dann entscheidet die Leitung).
pub async fn beitreten(
    State(z): State<Geteilt>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(b): Json<Beitritt>,
) -> Ergebnis<Response> {
    let adresse = zugang::adresse(&z, &headers, Some(peer));
    if z.fehlversuche.gesperrt(&adresse) {
        return Err(fehler(
            StatusCode::TOO_MANY_REQUESTS,
            "Zu viele Fehlversuche. Bitte später erneut versuchen.",
        ));
    }
    // Falsche Tokens zaehlen wie falsche Zugangscodes (kein Durchprobieren)
    let s = teilnahme(&z, &headers).inspect_err(|_| z.fehlversuche.merken(&adresse))?;
    let name = name_pruefen(&b.name).map_err(|e| fehler(StatusCode::BAD_REQUEST, e))?;
    let team = team_pruefen(b.team)?;
    if let Some(Geraet::Teilnehmer(t)) = geraet(&z, &headers, &s)? {
        if t.name.eq_ignore_ascii_case(&name) {
            return Ok(Json(serde_json::json!({ "status": "aktiv" })).into_response());
        }
    }
    let token = neues_token().map_err(intern)?;
    let hash = hash_hex(token.as_bytes());
    let status = match z.db.teilnehmer_per_name(&s.id, &name).map_err(intern)? {
        Some(t) => {
            z.db.uebernahme_anfragen(t.id, &hash).map_err(intern)?;
            "uebernahme"
        }
        None => {
            if z.db.teilnehmer_liste(&s.id).map_err(intern)?.len() >= MAX_TEILNEHMER {
                return Err(fehler(StatusCode::CONFLICT, "Diese Spielsitzung ist voll."));
            }
            let id = z.db.teilnehmer_anlegen(&s.id, &name, &hash, jetzt()).map_err(intern)?;
            z.db.teilnehmer_team(&s.id, id, team).map_err(intern)?;
            "aktiv"
        }
    };
    geaendert(&z, &s.id);
    let mut antwort = Json(serde_json::json!({ "status": status })).into_response();
    antwort
        .headers_mut()
        .insert(header::SET_COOKIE, geraet_cookie_mit(&z, GERAET_COOKIE, COOKIE_PFAD, &token));
    Ok(antwort)
}

#[derive(Deserialize)]
pub struct Waehlen {
    feld: usize,
}

/// `POST /api/schiffe/team/schiessen`: Feld fuer das eigene Team waehlen.
pub async fn schiessen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(w): Json<Waehlen>,
) -> Ergebnis<Response> {
    let s = teilnahme(&z, &headers)?;
    let t = mitglied(&z, &headers, &s)?;
    schuss_abgeben(&z, &s, t.team, w.feld, Some(&t.name))?;
    geaendert(&z, &s.id);
    Ok(ok())
}

/// Routen von Schiffe versenken: (mit Anmeldung, ohne Anmeldung). Uebersicht und Aufraeumen
/// teilt es sich mit dem Online-Bingo.
pub fn routen(z: Geteilt) -> (Router, Router) {
    let geschuetzt = Router::new().route("/api/schiffe/sitzung", post(anlegen)).with_state(z.clone());
    let oeffentlich = Router::new()
        .route("/api/schiffe/leitung", get(leitung_lesen))
        .route("/api/schiffe/leitung/zeichen", get(leitung_zeichen))
        .route("/api/schiffe/leitung/aktion", post(leitung_aktion))
        .route("/api/schiffe/leitung/qr", post(leitung_qr))
        .route("/api/schiffe/beitreten", post(beitreten))
        .route("/api/schiffe/team", get(team_lesen))
        .route("/api/schiffe/team/bilder", get(team_bilder))
        .route("/api/schiffe/team/schiessen", post(schiessen))
        .with_state(z);
    (geschuetzt, oeffentlich)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schuss(id: i64, team: u8, treffer: Option<bool>) -> Schuss {
        Schuss { id, team, feld: usize::try_from(id).unwrap_or_default(), treffer, von: None }
    }

    #[test]
    fn teams_wechseln_sich_ab() {
        let s = auswerten(1, 2, 8, &[]);
        assert_eq!((s.am_zug, s.treffer, s.ende), (1, [0, 0], None));
        let s = auswerten(1, 2, 8, &[schuss(0, 1, Some(false))]);
        assert_eq!(s.am_zug, 0, "nach der Entscheidung ist das andere Team dran");
        let s = auswerten(1, 2, 8, &[schuss(0, 1, Some(false)), schuss(1, 0, None)]);
        assert_eq!((s.am_zug, s.offen.map(|o| o.feld)), (0, Some(1)), "offenes Feld: Team bleibt am Zug");
    }

    #[test]
    fn ziel_erreicht_gewinnt() {
        let schuesse = [
            schuss(0, 0, Some(true)),
            schuss(1, 1, Some(true)),
            schuss(2, 0, Some(true)),
            schuss(3, 1, Some(false)),
        ];
        let s = auswerten(0, 2, 8, &schuesse);
        assert_eq!(s.treffer, [2, 1]);
        assert_eq!(s.ende, Some(Ende::Sieg { team: 0 }));
    }

    #[test]
    fn alle_felder_gewaehlt() {
        let mehr = [
            schuss(0, 0, Some(true)),
            schuss(1, 1, Some(false)),
            schuss(2, 0, Some(false)),
            schuss(3, 1, Some(false)),
        ];
        assert_eq!(auswerten(0, 2, 4, &mehr).ende, Some(Ende::Sieg { team: 0 }), "mehr Treffer gewinnt");
        let gleich = [
            schuss(0, 0, Some(true)),
            schuss(1, 1, Some(true)),
            schuss(2, 0, Some(false)),
            schuss(3, 1, Some(false)),
        ];
        assert_eq!(auswerten(0, 2, 4, &gleich).ende, Some(Ende::Unentschieden));
        assert_eq!(auswerten(0, 2, 4, &gleich[..3]).ende, None, "noch ein Feld frei");
    }

    #[test]
    fn zeichen_ohne_wiederholung_bis_der_vorrat_leer_ist() {
        let mut zufall = Zufall::new(7);
        let (erste, benutzt) = zeichen_waehlen(10, &[], 4, &mut zufall);
        assert_eq!(erste.len(), 4);
        assert_eq!(benutzt.len(), 4);
        let (zweite, benutzt) = zeichen_waehlen(10, &benutzt, 4, &mut zufall);
        assert!(zweite.iter().all(|z| !erste.contains(z)), "zweite Runde: nur neue Zeichen");
        assert_eq!(benutzt.len(), 8);
        // Nur noch 2 neue: beide kommen dran, der Rest aus dem Vorrat, neuer Durchgang
        let (dritte, benutzt) = zeichen_waehlen(10, &benutzt, 4, &mut zufall);
        let neu: Vec<usize> = (0..10).filter(|z| !erste.contains(z) && !zweite.contains(z)).collect();
        assert!(neu.iter().all(|z| dritte.contains(z)));
        assert_eq!(benutzt.len(), 4);
        let mut sortiert = dritte.clone();
        sortiert.sort_unstable();
        sortiert.dedup();
        assert_eq!(sortiert.len(), 4, "keine doppelten Zeichen auf dem Blatt");
    }

    #[test]
    fn lage_wie_auf_dem_blatt() {
        assert_eq!(lage(0, 8), "A1");
        assert_eq!(lage(7, 8), "H1");
        assert_eq!(lage(24, 8), "A4");
        assert_eq!(lage(31, 8), "H4");
    }

    #[test]
    fn blatt_und_teamnamen_werden_geprueft() {
        assert_eq!(blatt_pruefen(8, 4, 5).unwrap(), 32);
        assert!(blatt_pruefen(8, 4, 17).is_err(), "hoechstens halb so viele Treffer wie Felder");
        assert!(blatt_pruefen(8, 4, 0).is_err());
        assert!(blatt_pruefen(13, 4, 5).is_err());
        assert!(blatt_pruefen(1, 3, 1).is_err(), "mindestens 4 Felder");
        assert!(blatt_pruefen(2, ZEILEN_MAX + 1, 1).is_err());
        assert_eq!(teamname_pruefen("  Rote   Gruppe ").unwrap(), "Rote Gruppe");
        assert!(teamname_pruefen(" ").is_err());
        assert!(team_pruefen(2).is_err());
    }
}
