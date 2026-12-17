//! Device-independent request construction, parsing and departure selection.
use chrono::DateTime;
use serde_json::Value;

pub const REFRESH_MS: u32 = 30_000;
pub const STALE_SECONDS: i64 = 65;
pub const EXPIRE_SECONDS: i64 = 300;
pub const ROWS: usize = 5;
pub const MAX_RESPONSE_BYTES: usize = 32 * 1024;
pub const API_LIMIT: usize = 20;
const BASE: &str = "https://api.golemio.cz/v2/pid/departureboards";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub title: String,
    pub stops: String,
    pub stop_ids: String,
    pub cis_ids: String,
    pub lines: String,
    pub directions: String,
    pub demo: bool,
}
/// Interpret old manual empty markers as unset; new Deck forms supply null or empty.
pub fn optional_text(s: &str) -> &str {
    let trimmed = s.trim();
    if matches!(trimmed.to_lowercase().as_str(), "prázdné" | "prazdne") {
        ""
    } else {
        trimmed
    }
}
fn parts(s: &str) -> impl Iterator<Item = &str> {
    s.split(';').map(optional_text).filter(|s| !s.is_empty())
}
impl Config {
    pub fn url(&self) -> Option<String> {
        let cis: Vec<_> = parts(&self.cis_ids).collect();
        let ids: Vec<_> = parts(&self.stop_ids).collect();
        let names: Vec<_> = parts(&self.stops).collect();
        // Explicit CIS takes priority. Accept legacy all-numeric GTFS input as CIS.
        let (key, values) = if !cis.is_empty() {
            ("cisIds", cis)
        } else if !ids.is_empty() {
            if ids.iter().all(|id| id.bytes().all(|b| b.is_ascii_digit())) {
                ("cisIds", ids)
            } else {
                ("ids", ids)
            }
        } else {
            ("names", names)
        };
        if values.is_empty() || values.len() > 10 || values.iter().any(|v| v.len() > 200) {
            return None;
        }
        if key == "cisIds"
            && values.iter().any(|v| {
                !v.bytes().all(|b| b.is_ascii_digit())
                    || v.parse::<i32>().ok().filter(|n| *n > 0).is_none()
            })
        {
            return None;
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        for v in values {
            query.append_pair(key, v);
        }
        query
            .append_pair("minutesAfter", "60")
            .append_pair("minutesBefore", "0")
            .append_pair("limit", &API_LIMIT.to_string())
            .append_pair("order", "real");
        Some(format!("{BASE}?{}", query.finish()))
    }
    pub fn heading(&self) -> String {
        if !optional_text(&self.title).is_empty() {
            optional_text(&self.title).to_owned()
        } else if parts(&self.cis_ids).next().is_some() {
            format!(
                "Odjezdy PID · CIS {}",
                parts(&self.cis_ids).collect::<Vec<_>>().join(" / ")
            )
        } else if parts(&self.stop_ids).next().is_some() || parts(&self.stops).next().is_none() {
            "Odjezdy PID".into()
        } else {
            parts(&self.stops).collect::<Vec<_>>().join(" / ")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Departure {
    pub line: String,
    pub headsign: String,
    pub stop_id: String,
    pub stop_name: String,
    pub platform: String,
    pub trip_id: String,
    pub scheduled: i64,
    pub predicted: i64,
    pub realtime: bool,
    pub delay_seconds: Option<i64>,
    pub route_type: Option<i64>,
    pub at_stop: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub departures: Vec<Departure>,
    pub fetched_at: i64,
    pub skipped: usize,
    pub total_received: usize,
    pub canceled: usize,
    pub stop_names: Vec<String>,
}
fn timestamp(v: &Value) -> Option<i64> {
    DateTime::parse_from_rfc3339(v.as_str()?)
        .ok()
        .map(|t| t.timestamp())
}
fn string(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_owned()
}

fn parse_row(v: &Value) -> Option<Departure> {
    let line = string(&v["route"]["short_name"]);
    let headsign = string(&v["trip"]["headsign"]);
    if line.is_empty() || headsign.is_empty() {
        return None;
    }
    let scheduled = timestamp(&v["departure_timestamp"]["scheduled"])?;
    let predicted_time = timestamp(&v["departure_timestamp"]["predicted"]);
    let realtime =
        v["delay"]["is_available"].as_bool().unwrap_or(false) && predicted_time.is_some();
    Some(Departure {
        line,
        headsign,
        stop_id: string(&v["stop"]["id"]),
        stop_name: String::new(),
        platform: string(&v["stop"]["platform_code"]),
        trip_id: string(&v["trip"]["id"]),
        scheduled,
        predicted: predicted_time.unwrap_or(scheduled),
        realtime,
        delay_seconds: if realtime {
            v["delay"]["seconds"].as_i64()
        } else {
            None
        },
        route_type: v["route"]["type"].as_i64(),
        at_stop: v["trip"]["is_at_stop"].as_bool().unwrap_or(false) && realtime,
    })
}

pub fn parse_board(body: &[u8], now: i64) -> Result<Snapshot, &'static str> {
    if body.len() > MAX_RESPONSE_BYTES {
        return Err("Příliš velká odpověď – zvolte méně zastávek");
    }
    let root: Value = serde_json::from_slice(body).map_err(|_| "Neplatný JSON")?;
    let rows = root["departures"]
        .as_array()
        .ok_or("Chybí pole departures")?;
    if rows.len() > API_LIMIT {
        return Err("API překročilo limit odjezdů");
    }
    let mut departures = Vec::new();
    let mut skipped = 0;
    let mut canceled = 0;
    let mut stop_names = Vec::new();
    if let Some(stops) = root["stops"].as_array() {
        for stop in stops {
            let name = string(&stop["stop_name"]);
            if !name.is_empty() && !stop_names.contains(&name) {
                stop_names.push(name);
            }
        }
    }
    for v in rows {
        if v["trip"]["is_canceled"].as_bool() == Some(true) {
            canceled += 1;
            continue;
        }
        if let Some(mut d) = parse_row(v) {
            if let Some(stops) = root["stops"].as_array() {
                if let Some(stop) = stops
                    .iter()
                    .find(|s| s["stop_id"].as_str() == Some(d.stop_id.as_str()))
                {
                    d.stop_name = string(&stop["stop_name"]);
                }
            }
            departures.push(d);
        } else {
            skipped += 1;
        }
    }
    if skipped > 0 && departures.is_empty() {
        return Err("Neplatná data odjezdů");
    }
    Ok(Snapshot {
        departures,
        fetched_at: now,
        skipped,
        total_received: rows.len(),
        canceled,
        stop_names,
    })
}

pub fn visible<'a>(
    board: &'a Snapshot,
    config: &Config,
    now: i64,
    count: usize,
) -> Vec<&'a Departure> {
    let lines: Vec<_> = parts(&config.lines).map(str::to_lowercase).collect();
    let directions: Vec<_> = parts(&config.directions).map(str::to_lowercase).collect();
    let mut out: Vec<_> = board
        .departures
        .iter()
        .filter(|d| {
            d.predicted >= now
                && (lines.is_empty() || lines.contains(&d.line.to_lowercase()))
                && (directions.is_empty()
                    || directions
                        .iter()
                        .any(|s| d.headsign.to_lowercase().contains(s)))
        })
        .collect();
    out.sort_by_key(|d| d.predicted);
    // Duplicate records from overlapping stops are removed only if they refer to the same trip and boarding point.
    let mut seen = std::collections::HashSet::new();
    out.retain(|d| d.trip_id.is_empty() || seen.insert((&d.trip_id, &d.stop_id, d.predicted)));
    out.truncate(count);
    out
}

pub fn countdown(predicted: i64, now: i64) -> String {
    let delta = predicted.saturating_sub(now);
    if delta < 60 {
        "<1 min".into()
    } else {
        format!("{} min", delta / 60)
    }
}

pub fn demo(now: i64) -> Snapshot {
    let data = [
        ("22", "Bílá Hora", 0, 0),
        ("A", "Nemocnice Motol", 1, 120),
        ("16", "Kotlářka", 0, 300),
        ("135", "Florenc", 3, 480),
        ("22", "Nádraží Hostivař", 0, 660),
        ("A", "Depo Hostivař", 1, 840),
    ];
    Snapshot {
        fetched_at: now,
        skipped: 0,
        total_received: data.len(),
        canceled: 0,
        stop_names: vec!["Náměstí Míru".into()],
        departures: data
            .iter()
            .enumerate()
            .map(|(i, (line, headsign, mode, seconds))| Departure {
                line: (*line).into(),
                headsign: (*headsign).into(),
                stop_id: "DEMO".into(),
                stop_name: "Náměstí Míru".into(),
                platform: "".into(),
                trip_id: format!("demo-{i}"),
                scheduled: now + seconds + 30,
                predicted: now + seconds + 30,
                realtime: i % 2 == 0,
                delay_seconds: (i % 2 == 0).then_some(0),
                route_type: Some(*mode),
                at_stop: false,
            })
            .collect(),
    }
}

/// Map SDK transport outcomes and real HTTP codes to a safe diagnostic (no server body or token).
pub fn describe_fetch_status(status: u32) -> String {
    let detail = match status {
        0 => "Síť, DNS, TLS nebo časový limit",
        1000 => "Odpověď je příliš velká",
        1001 => "SDK odmítlo přístup – zkontrolujte účty a hostitele",
        1002 => "Požadavek zrušen",
        400 => "Chybná konfigurace zastávek",
        401 | 403 => "Neplatný token / přístup odmítnut",
        404 => "API nenalezlo zastávku – ověřte název, CIS nebo GTFS ID",
        413 => "Příliš mnoho zastávek – zmenšete výběr",
        429 => "Limit API – čekám",
        300..=399 => "Přesměrování API – nepovolené s tokenem",
        500..=599 => "Chyba serveru Golemio",
        _ => "Neočekávaná odpověď",
    };
    let kind = if (100..=999).contains(&status) {
        "HTTP"
    } else {
        "SDK"
    };
    format!("{kind} {status}: {detail}")
}

pub fn empty_reason(board: &Snapshot, config: &Config, now: i64) -> &'static str {
    if board.total_received == 0 {
        "Golemio vrátilo 0 odjezdů"
    } else if board.departures.is_empty() {
        "Pouze zrušené nebo neplatné spoje"
    } else if board.departures.iter().all(|d| d.predicted < now) {
        "Všechny obdržené odjezdy jsou již v minulosti"
    } else if parts(&config.lines).next().is_some()
        && !board.departures.iter().any(|d| {
            d.predicted >= now
                && parts(&config.lines).any(|line| line.to_lowercase() == d.line.to_lowercase())
        })
    {
        "Žádná z vybraných linek nemá odjezd v načtených datech"
    } else if parts(&config.directions).next().is_some() {
        "Žádný odjezd neodpovídá zvolenému směru a linkám"
    } else {
        "Žádné zobrazitelné odjezdy"
    }
}
