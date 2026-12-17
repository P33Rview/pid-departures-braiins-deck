use pid_departures::core::*;
use serde_json::{Value, json};
const NOW: i64 = 1_767_225_600; // 2026-01-01 00:00 UTC
fn row(
    line: &str,
    headsign: &str,
    scheduled: &str,
    predicted: Value,
    real: bool,
    canceled: bool,
) -> Value {
    json!({"route":{"short_name":line,"type":0},"trip":{"id":format!("{line}-{headsign}"),"headsign":headsign,"is_canceled":canceled},
     "stop":{"id":"U1Z1P","platform_code":"A"},"departure_timestamp":{"scheduled":scheduled,"predicted":predicted},
     "delay":{"is_available":real,"seconds":120}})
}
fn board(rows: Vec<Value>) -> Snapshot {
    let v = json!({"departures":rows,"stops":[{"stop_id":"U1Z1P","stop_name":"Zastávka"}]});
    parse_board(&serde_json::to_vec(&v).unwrap(), NOW).unwrap()
}
fn sample() -> Snapshot {
    board(vec![
        row(
            "22",
            "Bílá Hora",
            "2026-01-01T01:03:00+01:00",
            json!("2026-01-01T00:05:00Z"),
            true,
            false,
        ),
        row(
            "A",
            "Motol",
            "2026-01-01T00:02:00Z",
            Value::Null,
            false,
            false,
        ),
        row(
            "22",
            "Hostivař",
            "2026-01-01T00:01:00Z",
            Value::Null,
            false,
            true,
        ),
        row(
            "9",
            "Řepy",
            "2025-12-31T23:59:00Z",
            Value::Null,
            false,
            false,
        ),
    ])
}
#[test]
fn predicted_timestamp_and_timezone() {
    let b = sample();
    let d = &b.departures[0];
    assert_eq!(d.predicted, NOW + 300);
    assert_eq!(d.scheduled, NOW + 180);
    assert_eq!(d.delay_seconds, Some(120));
    assert_eq!(d.stop_name, "Zastávka");
}
#[test]
fn scheduled_only_and_cancellation() {
    let b = sample();
    assert_eq!(b.departures.len(), 3);
    let d = &b.departures[1];
    assert_eq!(d.predicted, NOW + 120);
    assert!(!d.realtime);
    assert_eq!(d.delay_seconds, None);
}
#[test]
fn filter_order_and_past() {
    let b = sample();
    let c = Config::default();
    let v = visible(&b, &c, NOW, 6);
    assert_eq!(
        v.iter().map(|d| d.line.as_str()).collect::<Vec<_>>(),
        ["A", "22"]
    );
    let c = Config {
        lines: "22; 16".into(),
        directions: "BÍLÁ; kotlářka".into(),
        ..c
    };
    assert_eq!(visible(&b, &c, NOW, 6)[0].headsign, "Bílá Hora");
}
#[test]
fn multiple_stops_and_url_encoding() {
    let c = Config {
        stops: "Náměstí Míru; Anděl & okolí".into(),
        ..Default::default()
    };
    let u = c.url().unwrap();
    let q = u.split_once('?').unwrap().1;
    let vals = form_urlencoded::parse(q.as_bytes())
        .filter(|(k, _)| k == "names")
        .map(|(_, v)| v.into_owned())
        .collect::<Vec<_>>();
    assert_eq!(vals, ["Náměstí Míru", "Anděl & okolí"]);
    assert!(!u.contains("token"));
}
#[test]
fn ids_take_precedence_and_no_empty_request() {
    let c = Config {
        stop_ids: "U1Z1P; U2Z1P".into(),
        stops: "A".into(),
        ..Default::default()
    };
    assert!(c.url().unwrap().contains("ids=U1Z1P&ids=U2Z1P"));
    assert!(Config::default().url().is_none());
}
#[test]
fn countdown_and_expiry() {
    assert_eq!(countdown(NOW + 59, NOW), "<1 min");
    assert_eq!(countdown(NOW + 120, NOW), "2 min");
    let b = sample();
    assert!(visible(&b, &Config::default(), NOW + 301, 6).is_empty());
}
#[test]
fn invalid_vs_valid_empty_response() {
    assert!(parse_board(b"{}", NOW).is_err());
    assert!(parse_board(b"not json", NOW).is_err());
    assert!(parse_board(br#"{"departures":[{}]}"#, NOW).is_err());
    assert!(
        parse_board(br#"{"departures":[]}"#, NOW)
            .unwrap()
            .departures
            .is_empty()
    );
}
#[test]
fn duplicate_and_row_limit() {
    let r = row(
        "22",
        "Bílá Hora",
        "2026-01-01T00:03:00Z",
        Value::Null,
        false,
        false,
    );
    let b = board(vec![r.clone(), r]);
    assert_eq!(visible(&b, &Config::default(), NOW, 6).len(), 1);
    assert_eq!(visible(&b, &Config::default(), NOW, 0).len(), 0);
}

#[test]
fn diagnostics_distinguish_transport_and_http_failures() {
    assert!(describe_fetch_status(0).contains("DNS"));
    assert!(describe_fetch_status(1001).contains("účty"));
    assert!(describe_fetch_status(401).contains("HTTP 401"));
    assert!(describe_fetch_status(503).contains("HTTP 503"));
    assert!(describe_fetch_status(1000).contains("velká"));
}

#[test]
fn explicit_cis_id_precedes_other_fields() {
    let c = Config {
        cis_ids: "62901; 59162".into(),
        stop_ids: "U837Z1P".into(),
        stops: "Vozovna Žižkov".into(),
        ..Default::default()
    };
    let url = c.url().unwrap();
    assert!(url.contains("cisIds=62901&cisIds=59162"));
    assert!(!url.contains("names="));
    assert!(!url.contains("&ids="));
}

#[test]
fn numeric_legacy_gtfs_input_is_treated_as_cis() {
    let c = Config {
        stop_ids: "62901".into(),
        ..Default::default()
    };
    assert!(c.url().unwrap().contains("cisIds=62901"));
    let c = Config {
        cis_ids: "oops".into(),
        ..c
    };
    assert!(c.url().is_none());
}

#[test]
fn reasons_for_empty_board_and_counts() {
    let b = sample();
    assert_eq!(b.total_received, 4);
    assert_eq!(b.canceled, 1);
    assert_eq!(b.stop_names, ["Zastávka"]);
    let c = Config {
        lines: "12345".into(),
        ..Default::default()
    };
    assert!(empty_reason(&b, &c, NOW).contains("vybraných linek"));
    let c = Config {
        directions: "neexistující směr".into(),
        ..Default::default()
    };
    assert!(empty_reason(&b, &c, NOW).contains("směru"));
    assert!(empty_reason(&b, &Config::default(), NOW + 301).contains("minulosti"));
    assert!(empty_reason(&board(vec![]), &Config::default(), NOW).contains("0 odjezdů"));
}

#[test]
fn response_budget_and_query_limit() {
    let c = Config {
        cis_ids: "62901".into(),
        ..Default::default()
    };
    assert!(c.url().unwrap().contains("&limit=20&"));
    assert!(parse_board(&vec![b' '; MAX_RESPONSE_BYTES + 1], NOW).is_err());
    let r = row(
        "22",
        "Bílá Hora",
        "2026-01-01T00:03:00Z",
        Value::Null,
        false,
        false,
    );
    assert_eq!(board(vec![r.clone(); API_LIMIT]).total_received, API_LIMIT);
    let overshoot = json!({"departures":vec![r; API_LIMIT + 1]});
    assert!(parse_board(&serde_json::to_vec(&overshoot).unwrap(), NOW).is_err());
}

#[test]
fn old_empty_placeholders_and_whitespace_never_filter_departures() {
    let b = sample();
    for marker in ["", " ", "Prázdné", " PRÁZDNÉ ", "PRAZDNE", " ; Prázdné ; "] {
        let c = Config {
            lines: marker.into(),
            directions: marker.into(),
            ..Default::default()
        };
        assert_eq!(
            visible(&b, &c, NOW, ROWS),
            visible(&b, &Config::default(), NOW, ROWS)
        );
    }
    let c = Config {
        lines: "Prázdné; 22".into(),
        directions: "Prázdné".into(),
        ..Default::default()
    };
    assert_eq!(visible(&b, &c, NOW, ROWS).len(), 1);
    assert_eq!(visible(&b, &c, NOW, ROWS)[0].line, "22");
}
#[test]
fn legacy_placeholders_never_override_valid_stop_or_title() {
    let c = Config {
        title: "Prázdné".into(),
        stops: "Vozovna Žižkov".into(),
        cis_ids: "Prázdné".into(),
        stop_ids: " PRÁZDNÉ ".into(),
        ..Default::default()
    };
    assert!(c.url().unwrap().contains("names=Vozovna+"));
    assert_eq!(c.heading(), "Vozovna Žižkov");
    let c = Config {
        cis_ids: "62901".into(),
        title: "Prázdné".into(),
        ..Default::default()
    };
    assert!(c.url().unwrap().contains("cisIds=62901"));
    assert_eq!(c.heading(), "Odjezdy PID · CIS 62901");
    assert!(
        Config {
            stops: "Prázdné".into(),
            cis_ids: "Prázdné".into(),
            stop_ids: "Prázdné".into(),
            ..Default::default()
        }
        .url()
        .is_none()
    );
}

#[test]
fn display_limit_selects_five_earliest_departures() {
    let mut b = demo(NOW);
    assert_eq!(b.departures.len(), 6);
    b.departures.reverse();
    let rows = visible(&b, &Config::default(), NOW, ROWS);
    assert_eq!(ROWS, 5);
    assert_eq!(rows.len(), 5);
    assert!(rows.windows(2).all(|w| w[0].predicted <= w[1].predicted));
    assert_eq!(rows[0].predicted, b.departures.last().unwrap().predicted);
    assert!(rows.iter().all(|d| d.predicted < b.departures[0].predicted));
}
