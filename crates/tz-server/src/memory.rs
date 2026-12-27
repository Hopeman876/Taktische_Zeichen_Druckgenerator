//! Online-Memory: ein gemeinsames Feld, auf dem Mitspieler oder zwei Teams reihum Karten aufdecken.
//!
//! - Spielsitzung, Zeichen, Teilnehmer, Teilnahme-Link, Uebersicht und Aufraeumen teilt sich das
//!   Spiel mit dem Online-Bingo (Tabellen `bingo_*`, Spalte `spielart = 'memory'`). Regeln:
//!   [`crate::partie`], hinterlegte Bilder: [`crate::paarbilder`].
//! - Modus `einzeln`: Jeder spielt fuer sich, reihum nach Beitritt; wer waehrend einer Runde
//!   beitritt, spielt ab der naechsten mit. Modus `teams`: zwei Teams, jedes Mitglied darf fuer
//!   sein Team aufdecken, auch neu hinzugekommene.
//! - Was unter einer verdeckten Karte liegt, sendet der Server nicht. Die Leitung sieht dasselbe
//!   Feld wie alle und kann es am Beamer zeigen.
//! - Passen zwei Karten nicht, bleiben sie einige Sekunden offen. Das Zudecken ergibt sich aus der
//!   Zeit ([`Partie::aktualisieren`]); ein Hintergrund-Task weckt danach die Live-Abfragen.

use std::net::SocketAddr;
use std::time::Duration;

use axum::extract::{ConnectInfo, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tz_core::bingo::Zufall;
use tz_core::katalog::VorlageRef;
use tz_core::spiel::SpielZeichen;

use crate::basis::Geteilt;
use crate::befehle::vorlage_relativ;
use crate::bingo::{
    bezeichnung_pruefen, fehler, geaendert, geraet_cookie_mit, geraet_mit, intern, leitung_fuer,
    name_pruefen, neue_kennung, nicht_beigetreten, nicht_gefunden, ok, qr_antwort, sitzung_loeschen,
    sitzung_speichern, teilnahme_fuer, teilnahme_token, zeichen_rendern, zufallszahl, Ergebnis, QrAnfrage,
    StandAbfrage, MAX_TEILNEHMER,
};
use crate::db_bingo::{BingoDb, Geraet, Sitzung, Teilnehmer};
use crate::db_memory::{MemoryDb, MemoryEinstellungen, MemoryRunde};
use crate::db_schiffe::SchiffeDb;
use crate::paarbilder::jpeg_url;
use crate::partie::{naechster_beginner, Partei, Partie, Seite, Zug};
use crate::schiffe::{team_pruefen, teamname_pruefen, zeichen_waehlen, STANDARD_TEAMS};
use crate::zugang::{self, hash_hex, jetzt, neues_token};

/// Spielart in der gemeinsamen Sitzungstabelle.
pub const SPIELART: &str = "memory";
const GERAET_COOKIE: &str = "tzdg_memory";
const COOKIE_PFAD: &str = "/api/memory";
const MODUS_EINZELN: &str = "einzeln";
const MODUS_TEAMS: &str = "teams";
/// Paare je Runde.
pub const PAARE_MIN: usize = 2;
pub const PAARE_MAX: usize = 32;
/// Vorgabe beim Anlegen (hoechstens so viele, wie Zeichen gewaehlt sind).
pub const STANDARD_PAARE: usize = 8;
/// So lange bleiben zwei nicht passende Karten offen (Sekunden).
pub const SEKUNDEN_MIN: u32 = 1;
pub const SEKUNDEN_MAX: u32 = 20;
pub const STANDARD_SEKUNDEN: u32 = 4;
const MS_JE_SEKUNDE: i64 = 1000;
/// Zuschlag beim Wecken, damit die Karten dann sicher abgelaufen sind.
const WECK_ZUSCHLAG: Duration = Duration::from_millis(30);

/// Hinterlegte Bilder, Einstellungen, aktuelle Runde und deren Bilder.
pub const SCHEMA: &str = "CREATE TABLE memory_bild (
        vorlage   TEXT PRIMARY KEY,
        gross     BLOB NOT NULL,
        klein     BLOB NOT NULL,
        geaendert INTEGER NOT NULL
    );
    CREATE TABLE memory_sitzung (
        sitzung_id TEXT PRIMARY KEY REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        team1      TEXT NOT NULL,
        team2      TEXT NOT NULL,
        paare      INTEGER NOT NULL,
        sekunden   INTEGER NOT NULL,
        bilder     INTEGER NOT NULL,
        vorlagen   TEXT NOT NULL,
        benutzt    TEXT NOT NULL,
        siege      TEXT NOT NULL,
        beginner   INTEGER
    );
    CREATE TABLE memory_runde (
        sitzung_id TEXT PRIMARY KEY REFERENCES bingo_sitzung(id) ON DELETE CASCADE,
        nr         INTEGER NOT NULL,
        laeuft     INTEGER NOT NULL,
        partie     TEXT NOT NULL
    );
    CREATE TABLE memory_rundenbild (
        sitzung_id TEXT NOT NULL REFERENCES memory_runde(sitzung_id) ON DELETE CASCADE,
        zeichen    INTEGER NOT NULL,
        bild       BLOB NOT NULL,
        PRIMARY KEY (sitzung_id, zeichen)
    );";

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

fn mitspieler(z: &Geteilt, headers: &HeaderMap, sitzung: &Sitzung) -> Ergebnis<Teilnehmer> {
    match geraet(z, headers, sitzung)? {
        Some(Geraet::Teilnehmer(t)) => Ok(t),
        _ => Err(nicht_beigetreten()),
    }
}

fn einstellungen(z: &Geteilt, s: &Sitzung) -> Ergebnis<MemoryEinstellungen> {
    z.db.memory_einstellungen(&s.id).map_err(intern)?.ok_or_else(nicht_gefunden)
}

fn jetzt_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Kennung eines Teams als Partei: negativ, damit sie nie mit einem Teilnehmer zusammenfaellt.
fn team_partei(team: u8) -> i64 {
    -(i64::from(team) + 1)
}

/// Partei, fuer die ein Teilnehmer in dieser Runde spielt.
fn partei_von(t: &Teilnehmer, teams: bool) -> i64 {
    if teams {
        team_partei(t.team)
    } else {
        t.id
    }
}

fn modus_pruefen(modus: &str) -> Ergebnis<()> {
    if [MODUS_EINZELN, MODUS_TEAMS].contains(&modus) {
        Ok(())
    } else {
        Err(fehler(StatusCode::BAD_REQUEST, "Unbekannter Modus."))
    }
}

fn paare_pruefen(paare: usize, vorrat: usize) -> Ergebnis<()> {
    if !(PAARE_MIN..=PAARE_MAX).contains(&paare) {
        return Err(fehler(StatusCode::BAD_REQUEST, format!("Paare {PAARE_MIN} bis {PAARE_MAX}.")));
    }
    if paare > vorrat {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("{paare} Paare brauchen {paare} Zeichen, die Spielsitzung hat nur {vorrat}."),
        ));
    }
    Ok(())
}

fn sekunden_pruefen(sekunden: u32) -> Ergebnis<()> {
    if (SEKUNDEN_MIN..=SEKUNDEN_MAX).contains(&sekunden) {
        Ok(())
    } else {
        Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Karten bleiben {SEKUNDEN_MIN} bis {SEKUNDEN_MAX} Sekunden offen."),
        ))
    }
}

/// Aktuelle Runde mit bereits zugedeckten abgelaufenen Karten.
fn runde_lesen(z: &Geteilt, sitzung: &str) -> Result<Option<MemoryRunde>, String> {
    Ok(z.db.memory_runde(sitzung)?.map(|mut r| {
        r.partie.aktualisieren(jetzt_ms());
        r
    }))
}

// --- Anlegen (mit Zugangscode) --------------------------------------------------------------

#[derive(Deserialize)]
pub struct NeueSitzung {
    zeichen: Vec<SpielZeichen>,
    #[serde(default)]
    bezeichnung: String,
    modus: String,
}

/// `POST /api/memory/sitzung`: Spielsitzung anlegen; liefert Leitungs-Token und Kennung.
pub async fn anlegen(State(z): State<Geteilt>, Json(a): Json<NeueSitzung>) -> Ergebnis<Response> {
    let bezeichnung = bezeichnung_pruefen(&a.bezeichnung)?;
    modus_pruefen(&a.modus)?;
    if a.zeichen.len() < PAARE_MIN {
        return Err(fehler(
            StatusCode::BAD_REQUEST,
            format!("Bitte mindestens {PAARE_MIN} Zeichen auswählen."),
        ));
    }
    let vorlagen = a
        .zeichen
        .iter()
        .map(|s| match &s.vorlage {
            VorlageRef::Datei { pfad } => vorlage_relativ(&z.konfig.vorlagen, pfad),
            VorlageRef::Blanko { .. } => Err("Blanko-Vorlagen eignen sich nicht für Online-Spiele.".into()),
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| fehler(StatusCode::BAD_REQUEST, e))?;
    let zeichen = zeichen_rendern(&z, a.zeichen).await?;
    let (id, leitung) = neue_kennung()?;
    let sitzung = Sitzung { id, spielart: SPIELART.into(), modus: a.modus, bezeichnung };
    sitzung_speichern(&z, &sitzung, &leitung, &zeichen)?;
    let e = MemoryEinstellungen {
        teams: STANDARD_TEAMS.map(String::from),
        paare: STANDARD_PAARE.min(zeichen.len()),
        sekunden: STANDARD_SEKUNDEN,
        bilder: true,
        vorlagen,
        benutzt: Vec::new(),
        siege: Default::default(),
        beginner: None,
    };
    if let Err(e) = z.db.memory_einstellungen_speichern(&sitzung.id, &e) {
        // Ohne Einstellungen ist die Sitzung nicht spielbar: gleich wieder entfernen
        let _ = sitzung_loeschen(&z, &sitzung.id);
        return Err(intern(e));
    }
    log::info!("Memory-Spielsitzung angelegt ({} Zeichen)", zeichen.len());
    Ok(Json(serde_json::json!({ "leitung": leitung, "id": sitzung.id })).into_response())
}

// --- Ansichten -------------------------------------------------------------------------------

#[derive(Serialize)]
struct KartenZeile {
    /// Nur bei offenen Karten: Zeichen-Nummer und Haelfte des Paares.
    zeichen: Option<usize>,
    seite: Option<Seite>,
    /// Partei, der das gefundene Paar gehoert.
    partei: Option<i64>,
}

#[derive(Serialize)]
struct FundZeile {
    zeichen: usize,
    partei: i64,
    von: Option<String>,
}

#[derive(Serialize)]
struct RundeZeile {
    nr: i64,
    laeuft: bool,
    teams: bool,
    karten: Vec<KartenZeile>,
    parteien: Vec<Partei>,
    /// Kennung der Partei am Zug (`None` nach Rundenende).
    am_zug: Option<i64>,
    /// Offene Karten in der Reihenfolge des Aufdeckens.
    offen: Vec<usize>,
    /// Zwei nicht passende Karten liegen offen und werden gleich verdeckt.
    wartet: bool,
    /// Gefundene Paare, neuestes zuletzt.
    gefunden: Vec<FundZeile>,
    zuege: usize,
    /// Alle Paare gefunden (sonst vorzeitig beendet).
    fertig: bool,
    sieger: Vec<i64>,
}

fn runde_zeile(r: MemoryRunde) -> RundeZeile {
    let p = r.partie;
    let karten = p
        .karten
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let partei = p.gefunden_von(k.zeichen);
            let auf = partei.is_some() || p.offen.contains(&i);
            KartenZeile { zeichen: auf.then_some(k.zeichen), seite: auf.then_some(k.seite), partei }
        })
        .collect();
    RundeZeile {
        nr: r.nr,
        laeuft: p.laeuft,
        teams: p.teams,
        karten,
        am_zug: p.dran().filter(|_| p.laeuft).map(|x| x.id),
        wartet: p.wartet(),
        fertig: p.fertig(),
        sieger: p.sieger(),
        zuege: p.zuege,
        gefunden: p
            .gefunden
            .into_iter()
            .map(|f| FundZeile { zeichen: f.zeichen, partei: f.partei, von: f.von })
            .collect(),
        parteien: p.parteien,
        offen: p.offen,
    }
}

#[derive(Serialize)]
struct TeilnehmerZeile {
    id: i64,
    name: String,
    team: u8,
    /// Ein anderes Geraet moechte diesen Namen uebernehmen.
    uebernahme: bool,
    /// Gewonnene Runden (Modus „einzeln“).
    siege: usize,
}

#[derive(Serialize)]
struct TeamZeile {
    name: String,
    siege: usize,
    mitglieder: usize,
}

fn teams_zeilen(e: &MemoryEinstellungen, teilnehmer: &[Teilnehmer]) -> Vec<TeamZeile> {
    (0u8..)
        .zip(&e.teams)
        .map(|(team, name)| TeamZeile {
            name: name.clone(),
            siege: e.siege.get(&team_partei(team)).copied().unwrap_or(0),
            mitglieder: teilnehmer.iter().filter(|t| t.team == team).count(),
        })
        .collect()
}

#[derive(Serialize)]
struct RundenVorgaben {
    paare: usize,
    sekunden: u32,
    bilder: bool,
}

#[derive(Serialize)]
pub struct LeitungAnsicht {
    stand: u64,
    id: String,
    modus: String,
    bezeichnung: String,
    teilnahme: String,
    teams: Vec<TeamZeile>,
    teilnehmer: Vec<TeilnehmerZeile>,
    runde: Option<RundeZeile>,
    /// Vorgaben fuer die naechste Runde.
    einstellungen: RundenVorgaben,
    /// Zeichen im Vorrat der Sitzung und wie viele davon ein hinterlegtes Bild haben.
    anzahl_zeichen: usize,
    anzahl_bilder: usize,
    max_teilnehmer: usize,
    app_url: Option<String>,
}

fn leitung_ansicht(z: &Geteilt, s: &Sitzung, token: &str, stand: u64) -> Result<LeitungAnsicht, String> {
    let e = z.db.memory_einstellungen(&s.id)?.ok_or("Einstellungen fehlen")?;
    let teilnehmer = z.db.teilnehmer_liste(&s.id)?;
    let bilder = z.db.paarbilder()?;
    Ok(LeitungAnsicht {
        stand,
        id: s.id.clone(),
        modus: s.modus.clone(),
        bezeichnung: s.bezeichnung.clone(),
        teilnahme: teilnahme_token(token),
        teams: teams_zeilen(&e, &teilnehmer),
        teilnehmer: teilnehmer
            .into_iter()
            .map(|t| TeilnehmerZeile {
                siege: e.siege.get(&t.id).copied().unwrap_or(0),
                id: t.id,
                name: t.name,
                team: t.team,
                uebernahme: t.uebernahme,
            })
            .collect(),
        runde: runde_lesen(z, &s.id)?.map(runde_zeile),
        einstellungen: RundenVorgaben { paare: e.paare, sekunden: e.sekunden, bilder: e.bilder },
        anzahl_zeichen: e.vorlagen.len(),
        anzahl_bilder: e.vorlagen.iter().filter(|v| bilder.iter().any(|b| b.vorlage == **v)).count(),
        max_teilnehmer: MAX_TEILNEHMER,
        app_url: z.konfig.app_url.clone(),
    })
}

/// `GET /api/memory/leitung?stand=n`
pub async fn leitung_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<LeitungAnsicht>> {
    let (s, _) = leitung(&z, &headers)?;
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    // Nach dem Warten neu lesen: die Sitzung kann inzwischen beendet sein
    let (s, token) = leitung(&z, &headers)?;
    leitung_ansicht(&z, &s, &token, stand).map(Json).map_err(intern)
}

/// `POST /api/memory/leitung/qr`: QR-Code (SVG) fuer den Teilnahme-Link.
pub async fn leitung_qr(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(a): Json<QrAnfrage>,
) -> Ergebnis<Response> {
    leitung(&z, &headers)?;
    qr_antwort(&a)
}

#[derive(Serialize)]
pub struct Motiv {
    zeichen: usize,
    name: String,
    /// Das taktische Zeichen.
    bild: String,
    /// Hinterlegtes Bild fuer die zweite Karte; sonst zeigt sie den Namen.
    paarbild: Option<String>,
}

/// Motive der aktuellen Runde. Welches Motiv unter welcher Karte liegt, steht hier nicht.
fn motive(z: &Geteilt, s: &Sitzung) -> Result<Vec<Motiv>, String> {
    let Some(r) = z.db.memory_runde(&s.id)? else { return Ok(Vec::new()) };
    let bilder = z.db.memory_rundenbilder(&s.id)?;
    Ok(z.db
        .bingo_zeichen(&s.id)?
        .into_iter()
        .filter(|(nr, _, _)| r.partie.karten.iter().any(|k| k.zeichen == *nr))
        .map(|(zeichen, name, bild)| Motiv {
            zeichen,
            name,
            bild,
            paarbild: bilder.get(&zeichen).map(|b| jpeg_url(b)),
        })
        .collect())
}

/// `GET /api/memory/leitung/motive`
pub async fn leitung_motive(State(z): State<Geteilt>, headers: HeaderMap) -> Ergebnis<Json<Vec<Motiv>>> {
    let (s, _) = leitung(&z, &headers)?;
    motive(&z, &s).map(Json).map_err(intern)
}

/// `GET /api/memory/spieler/motive`: nur fuer Beigetretene.
pub async fn spieler_motive(State(z): State<Geteilt>, headers: HeaderMap) -> Ergebnis<Json<Vec<Motiv>>> {
    let s = teilnahme(&z, &headers)?;
    mitspieler(&z, &headers, &s)?;
    motive(&z, &s).map(Json).map_err(intern)
}

#[derive(Serialize)]
struct Ich {
    name: String,
    team: u8,
    /// `aktiv` oder `uebernahme` (wartet auf die Leitung).
    status: &'static str,
    /// Eigene Partei in der aktuellen Runde (`None` = spielt ab der naechsten mit).
    partei: Option<i64>,
}

#[derive(Serialize)]
pub struct SpielerAnsicht {
    stand: u64,
    modus: String,
    ich: Option<Ich>,
    teams: Vec<TeamZeile>,
    mitspieler: usize,
    runde: Option<RundeZeile>,
}

fn spieler_ansicht(z: &Geteilt, s: &Sitzung, headers: &HeaderMap, stand: u64) -> Ergebnis<SpielerAnsicht> {
    let e = einstellungen(z, s)?;
    let teilnehmer = z.db.teilnehmer_liste(&s.id).map_err(intern)?;
    let runde = runde_lesen(z, &s.id).map_err(intern)?;
    let (ich, runde) = match geraet(z, headers, s)? {
        Some(Geraet::Teilnehmer(t)) => {
            let partei = runde.as_ref().and_then(|r| {
                let id = partei_von(&t, r.partie.teams);
                r.partie.parteien.iter().any(|p| p.id == id && !p.weg).then_some(id)
            });
            (Some(Ich { name: t.name, team: t.team, status: "aktiv", partei }), runde)
        }
        Some(Geraet::WartetAufUebernahme(t)) => {
            (Some(Ich { name: t.name, team: t.team, status: "uebernahme", partei: None }), None)
        }
        None => (None, None),
    };
    Ok(SpielerAnsicht {
        stand,
        modus: s.modus.clone(),
        ich,
        teams: teams_zeilen(&e, &teilnehmer),
        mitspieler: teilnehmer.len(),
        runde: runde.map(runde_zeile),
    })
}

/// `GET /api/memory/spieler?stand=n`
pub async fn spieler_lesen(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Query(q): Query<StandAbfrage>,
) -> Ergebnis<Json<SpielerAnsicht>> {
    let s = teilnahme(&z, &headers)?;
    let stand = z.bingo.abwarten(&s.id, q.stand).await;
    let s = teilnahme(&z, &headers)?;
    spieler_ansicht(&z, &s, &headers, stand).map(Json)
}

// --- Spielzuege -------------------------------------------------------------------------------

/// Aendert die aktuelle Runde; Regelverstoesse werden als 409 gemeldet.
fn runde_aendern<T>(
    z: &Geteilt,
    s: &Sitzung,
    aendern: impl FnOnce(&mut Partie) -> Result<T, String>,
) -> Ergebnis<(T, Partie)> {
    z.db.memory_runde_aendern(&s.id, aendern)
        .map_err(intern)?
        .unwrap_or_else(|| Err("Es läuft keine Runde.".into()))
        .map_err(|e| fehler(StatusCode::CONFLICT, e))
}

/// Karte aufdecken: `teilnehmer` fuer seine Partei, `None` = die Leitung fuer die Partei am Zug.
fn aufdecken(z: &Geteilt, s: &Sitzung, karte: usize, teilnehmer: Option<&Teilnehmer>) -> Ergebnis<()> {
    let mut e = einstellungen(z, s)?;
    let sichtbar_ms = i64::from(e.sekunden) * MS_JE_SEKUNDE;
    let (zug, partie) = runde_aendern(z, s, |p| {
        let jetzt = jetzt_ms();
        p.aktualisieren(jetzt);
        let partei = match teilnehmer {
            Some(t) => partei_von(t, p.teams),
            None => p.dran().map_or(0, |x| x.id),
        };
        p.aufdecken(partei, karte, teilnehmer.map(|t| t.name.as_str()), jetzt, sichtbar_ms)
    })?;
    if zug == Zug::Daneben {
        wecken_nach(z, &s.id, Duration::from_secs(e.sekunden.into()) + WECK_ZUSCHLAG);
    }
    if !partie.laeuft {
        for id in partie.sieger() {
            *e.siege.entry(id).or_default() += 1;
        }
        z.db.memory_einstellungen_speichern(&s.id, &e).map_err(intern)?;
        log::info!("Memory-Runde beendet ({} Paare, {} Zuege)", partie.paare(), partie.zuege);
    }
    Ok(())
}

/// Live-Abfragen wecken, sobald die offenen Karten abgelaufen sind.
fn wecken_nach(z: &Geteilt, sitzung: &str, dauer: Duration) {
    let (z, id) = (z.clone(), sitzung.to_string());
    tokio::spawn(async move {
        tokio::time::sleep(dauer).await;
        z.bingo.melden(&id);
    });
}

/// Parteien der naechsten Runde in Zugreihenfolge.
fn parteien(modus: &str, e: &MemoryEinstellungen, teilnehmer: &[Teilnehmer]) -> Vec<Partei> {
    if modus == MODUS_TEAMS {
        (0u8..).zip(&e.teams).map(|(team, name)| Partei::neu(team_partei(team), name)).collect()
    } else {
        teilnehmer.iter().map(|t| Partei::neu(t.id, &t.name)).collect()
    }
}

fn runde_starten(z: &Geteilt, s: &Sitzung, paare: usize, sekunden: u32, bilder: bool) -> Ergebnis<()> {
    let mut e = einstellungen(z, s)?;
    paare_pruefen(paare, e.vorlagen.len())?;
    sekunden_pruefen(sekunden)?;
    let vorherige = z.db.memory_runde(&s.id).map_err(intern)?;
    if vorherige.as_ref().is_some_and(|r| r.partie.laeuft) {
        return Err(fehler(StatusCode::CONFLICT, "Bitte zuerst die laufende Runde beenden."));
    }
    let liste = parteien(&s.modus, &e, &z.db.teilnehmer_liste(&s.id).map_err(intern)?);
    if liste.is_empty() {
        return Err(fehler(StatusCode::CONFLICT, "Es ist noch niemand beigetreten."));
    }
    let mut zufall = Zufall::new(zufallszahl()?);
    let (wahl, benutzt) = zeichen_waehlen(e.vorlagen.len(), &e.benutzt, paare, &mut zufall);
    let am_zug = naechster_beginner(&liste, e.beginner, zufallszahl()?);
    let partie = Partie::neu(&wahl, liste, s.modus == MODUS_TEAMS, am_zug, &mut zufall);
    let mit_bild: Vec<(usize, &str)> =
        if bilder { wahl.iter().map(|&n| (n, e.vorlagen[n].as_str())).collect() } else { Vec::new() };
    let beginner = partie.beginner;
    let runde = MemoryRunde { nr: vorherige.map_or(1, |r| r.nr + 1), partie };
    z.db.memory_runde_anlegen(&s.id, &runde, &mit_bild).map_err(intern)?;
    e.paare = paare;
    e.sekunden = sekunden;
    e.bilder = bilder;
    e.benutzt = benutzt;
    e.beginner = Some(beginner);
    z.db.memory_einstellungen_speichern(&s.id, &e).map_err(intern)?;
    log::info!("Memory-Runde {} gestartet ({paare} Paare)", runde.nr);
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "aktion", rename_all = "snake_case")]
pub enum Aktion {
    Bezeichnung {
        bezeichnung: String,
    },
    /// Jeder fuer sich oder zwei Teams (nur zwischen zwei Runden).
    Modus {
        modus: String,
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
        paare: usize,
        sekunden: u32,
        bilder: bool,
    },
    /// Karte stellvertretend fuer die Partei am Zug aufdecken (z. B. auf Zuruf am Beamer).
    Aufdecken {
        karte: usize,
    },
    /// Offene Karten sofort verdecken, die naechste Partei ist dran.
    Weiter,
    RundeBeenden,
    SitzungBeenden,
}

fn aktion_ausfuehren(z: &Geteilt, s: &Sitzung, a: Aktion) -> Ergebnis<()> {
    match a {
        Aktion::Bezeichnung { bezeichnung } => {
            z.db.bingo_bezeichnung(&s.id, &bezeichnung_pruefen(&bezeichnung)?).map_err(intern)
        }
        Aktion::Modus { modus } => {
            modus_pruefen(&modus)?;
            if z.db.memory_runde(&s.id).map_err(intern)?.is_some_and(|r| r.partie.laeuft) {
                return Err(fehler(StatusCode::CONFLICT, "Bitte zuerst die laufende Runde beenden."));
            }
            z.db.bingo_modus(&s.id, &modus).map_err(intern)
        }
        Aktion::Teams { namen } => {
            let mut e = einstellungen(z, s)?;
            e.teams = [teamname_pruefen(&namen[0])?, teamname_pruefen(&namen[1])?];
            z.db.memory_einstellungen_speichern(&s.id, &e).map_err(intern)?;
            // Die laufende Runde zeigt die Namen ebenfalls
            z.db.memory_runde_aendern(&s.id, |p| {
                if p.teams {
                    for (partei, name) in p.parteien.iter_mut().zip(e.teams) {
                        partei.name = name;
                    }
                }
                Ok(())
            })
            .map(|_| ())
            .map_err(intern)
        }
        Aktion::Entfernen { teilnehmer } => {
            z.db.teilnehmer_entfernen(&s.id, teilnehmer).map_err(intern)?;
            // Teams haben negative Kennungen und bleiben davon unberuehrt
            z.db.memory_runde_aendern(&s.id, |p| {
                p.aktualisieren(jetzt_ms());
                p.entfernen(teilnehmer);
                Ok(())
            })
            .map(|_| ())
            .map_err(intern)
        }
        Aktion::Uebernahme { teilnehmer, erlauben } => {
            z.db.uebernahme_entscheiden(&s.id, teilnehmer, erlauben).map(|_| ()).map_err(intern)
        }
        Aktion::Team { teilnehmer, team } => {
            z.db.teilnehmer_team(&s.id, teilnehmer, team_pruefen(team)?).map(|_| ()).map_err(intern)
        }
        Aktion::Starten { paare, sekunden, bilder } => runde_starten(z, s, paare, sekunden, bilder),
        Aktion::Aufdecken { karte } => aufdecken(z, s, karte, None),
        Aktion::Weiter => runde_aendern(z, s, |p| {
            // Sind die Karten gerade von selbst verdeckt worden, ist der Naechste schon dran
            let wartete = p.wartet();
            p.aktualisieren(jetzt_ms());
            if wartete && !p.wartet() {
                return Ok(());
            }
            p.abgeben()
        })
        .map(|_| ()),
        Aktion::RundeBeenden => {
            z.db.memory_runde_aendern(&s.id, |p| {
                p.offen.clear();
                p.laeuft = false;
                Ok(())
            })
            .map(|_| ())
            .map_err(intern)
        }
        Aktion::SitzungBeenden => {
            sitzung_loeschen(z, &s.id).map_err(intern)?;
            log::info!("Memory-Spielsitzung beendet und geloescht");
            Ok(())
        }
    }
}

/// `POST /api/memory/leitung/aktion`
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
    /// Ohne Angabe kommt man in das kleinere Team.
    #[serde(default)]
    team: Option<u8>,
}

/// `POST /api/memory/beitreten`: mit Namen beitreten oder einen Namen auf diesem Geraet
/// uebernehmen (dann entscheidet die Leitung).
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
    let wunsch = b.team.map(team_pruefen).transpose()?;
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
            let liste = z.db.teilnehmer_liste(&s.id).map_err(intern)?;
            if liste.len() >= MAX_TEILNEHMER {
                return Err(fehler(StatusCode::CONFLICT, "Diese Spielsitzung ist voll."));
            }
            let zweites = liste.iter().filter(|t| t.team == 1).count();
            let team = wunsch.unwrap_or(u8::from(liste.len() - zweites > zweites));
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
pub struct Karte {
    karte: usize,
}

/// `POST /api/memory/spieler/aufdecken`: Karte fuer sich bzw. das eigene Team aufdecken.
pub async fn spieler_aufdecken(
    State(z): State<Geteilt>,
    headers: HeaderMap,
    Json(k): Json<Karte>,
) -> Ergebnis<Response> {
    let s = teilnahme(&z, &headers)?;
    let t = mitspieler(&z, &headers, &s)?;
    aufdecken(&z, &s, k.karte, Some(&t))?;
    geaendert(&z, &s.id);
    Ok(ok())
}

/// Routen von Online-Memory: (mit Anmeldung, ohne Anmeldung). Uebersicht und Aufraeumen teilt es
/// sich mit dem Online-Bingo.
pub fn routen(z: Geteilt) -> (Router, Router) {
    let geschuetzt = Router::new().route("/api/memory/sitzung", post(anlegen)).with_state(z.clone());
    let oeffentlich = Router::new()
        .route("/api/memory/leitung", get(leitung_lesen))
        .route("/api/memory/leitung/motive", get(leitung_motive))
        .route("/api/memory/leitung/aktion", post(leitung_aktion))
        .route("/api/memory/leitung/qr", post(leitung_qr))
        .route("/api/memory/beitreten", post(beitreten))
        .route("/api/memory/spieler", get(spieler_lesen))
        .route("/api/memory/spieler/motive", get(spieler_motive))
        .route("/api/memory/spieler/aufdecken", post(spieler_aufdecken))
        .with_state(z);
    (geschuetzt, oeffentlich)
}
