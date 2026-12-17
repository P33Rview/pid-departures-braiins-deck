//! Braiins Deck adapter. Secrets are substituted by the host, never read here.
use crate::core::{self, Config, Snapshot};
use bmc_wasm_sdk::*;
use std::cell::{Cell, RefCell};

const TOKEN: &str = "{{ credential.golemio.token }}";
const DARK: Color = Color::from_rgb(12, 17, 23);
const WHITE: Color = Color::from_rgb(244, 246, 248);
const MUTED: Color = Color::from_rgb(161, 174, 187);
const AMBER: Color = Color::from_rgb(255, 195, 86);
const GREEN: Color = Color::from_rgb(83, 208, 144);
const RULE: Color = Color::from_rgb(42, 52, 62);

#[derive(Default)]
struct State {
    board: Option<Snapshot>,
    error: Option<String>,
}
thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static POLL: Cell<Option<PollHandle>> = const { Cell::new(None) };
    static CONFIG: RefCell<Config> = RefCell::new(Config::default());
    static DEMO_ANCHOR: Cell<i64> = const { Cell::new(0) };
}

fn config() -> Config {
    let p = params::current();
    let get = |key| core::optional_text(p.get_str(key).unwrap_or_default()).to_owned();
    Config {
        title: get("title"),
        stops: get("stops"),
        stop_ids: get("stop_ids"),
        cis_ids: get("cis_ids"),
        lines: get("lines"),
        directions: get("directions"),
        demo: p
            .get_bool("demo")
            .or_else(|| p.get_str("demo").map(|v| v == "true" || v == "1"))
            .or_else(|| p.get_i32("demo").map(|v| v != 0))
            .unwrap_or(false),
    }
}
fn ready(c: &Config) -> bool {
    !c.demo && c.url().is_some() && credentials::current().is_bound("golemio")
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    let c = config();
    CONFIG.with(|v| *v.borrow_mut() = c.clone());
    let h = register_poll(
        build_request,
        on_response,
        PollConfig {
            interval_ms: Some(core::REFRESH_MS),
            retry_ms: core::REFRESH_MS,
            enabled: ready(&c),
            ..Default::default()
        },
    );
    POLL.with(|p| p.set(Some(h)));
}
fn build_request(_: PollHandle) -> Option<FetchSpec> {
    let c = config();
    if !ready(&c) {
        return None;
    }
    Some(
        FetchSpec::get(c.url()?)
            .headers(format!(
                "X-Access-Token: {TOKEN}\nAccept: application/json\nAccept-Encoding: identity"
            ))
            .timeout(std::time::Duration::from_secs(20)),
    )
}
fn on_response(handle: PollHandle, response: &FetchResponse) {
    if !ready(&config()) {
        return;
    }
    let now = SystemTime::now().unix_secs;
    let result = if response.ok() {
        core::parse_board(response.body(), now)
            .map_err(|e| format!("HTTP {}: {e}", response.status))
    } else {
        Err(core::describe_fetch_status(response.status))
    };
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        match result {
            Ok(board) => {
                s.board = Some(board);
                s.error = None;
            }
            Err(e) => {
                s.error = Some(e);
            }
        }
    });
    if response.status == 429 {
        handle.retry_after(120_000);
    }
    request_frame();
}
fn restart() {
    let c = config();
    STATE.with(|s| *s.borrow_mut() = State::default());
    DEMO_ANCHOR.with(|a| a.set(0));
    POLL.with(|v| {
        if let Some(h) = v.get() {
            if ready(&c) {
                if h.enabled() {
                    h.invalidate();
                } else {
                    h.set_enabled(true);
                }
            } else {
                h.set_enabled(false);
            }
        }
    });
    request_frame();
}
#[unsafe(no_mangle)]
pub extern "C" fn on_params_update() {
    let c = config();
    let fetch_changed = CONFIG.with(|v| {
        let mut old = v.borrow_mut();
        let changed = old.stops != c.stops
            || old.stop_ids != c.stop_ids
            || old.cis_ids != c.cis_ids
            || old.demo != c.demo;
        *old = c;
        changed
    });
    if fetch_changed {
        restart();
    } else {
        request_frame();
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn on_credentials_update() {
    restart();
}

fn color(d: &core::Departure) -> Color {
    match (d.route_type, d.line.as_str()) {
        (Some(1), "A") => Color::from_rgb(0, 130, 72),
        (Some(1), "B") => Color::from_rgb(175, 125, 0),
        (Some(1), "C") | (Some(0), _) => Color::from_rgb(180, 39, 50),
        (Some(2), _) => Color::from_rgb(26, 92, 152),
        (Some(3 | 11), _) => Color::from_rgb(37, 104, 151),
        _ => Color::from_rgb(70, 81, 96),
    }
}
fn label(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    value: impl Into<String>,
    size: u32,
    color: Color,
    align: TextAlign,
    bold: bool,
) -> Draw {
    Draw::autofit_text(
        x,
        y,
        w,
        h,
        value,
        TextStyle {
            size,
            color,
            align,
            vertical_align: VerticalAlign::Center,
            weight: if bold {
                FontWeight::BOLD
            } else {
                FontWeight::REGULAR
            },
            ..Default::default()
        },
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn render(_delta_ms: u32) {
    let viewport = widget_viewport();
    let now = SystemTime::now().unix_secs;
    let c = config();
    let w = viewport.width as f32;
    let h = viewport.height as f32;
    let mut draws = vec![Draw::rect(0., 0., w, h, DARK)];
    let header = if c.demo {
        "DEMO • Náměstí Míru".to_owned()
    } else if !c.title.trim().is_empty() {
        c.heading()
    } else {
        STATE
            .with(|state| {
                state
                    .borrow()
                    .board
                    .as_ref()
                    .filter(|b| !b.stop_names.is_empty())
                    .map(|b| b.stop_names.join(" / "))
            })
            .unwrap_or_else(|| c.heading())
    };
    draws.push(label(
        26.,
        10.,
        w - 220.,
        53.,
        header,
        42,
        WHITE,
        TextAlign::Left,
        true,
    ));
    let clock = SystemTime { unix_secs: now }
        .local(&Tz::from_runtime("Europe/Prague"))
        .map_or_else(
            || "--:--".into(),
            |t| format!("{:02}:{:02}", t.hour, t.minute),
        );
    draws.push(label(
        w - 170.,
        10.,
        144.,
        53.,
        clock,
        38,
        WHITE,
        TextAlign::Right,
        true,
    ));
    draws.push(Draw::rect(26., 68., w - 52., 2., RULE));
    for (x, width, t, align) in [
        (26., 108., "LINKA", TextAlign::Center),
        (156., w - 530., "SMĚR / ZASTÁVKA", TextAlign::Left),
        (w - 350., 120., "ZPOŽDĚNÍ", TextAlign::Right),
        (w - 208., 182., "ODJEZD", TextAlign::Right),
    ] {
        draws.push(label(x, 74., width, 28., t, 18, MUTED, align, true));
    }
    STATE.with(|state| {
        let s = state.borrow();
        let demo = c.demo.then(|| {
            let anchor = DEMO_ANCHOR.with(|cell| {
                let a = cell.get();
                if a == 0 || now < a || now - a >= 900 {
                    cell.set(now);
                    now
                } else {
                    a
                }
            });
            core::demo(anchor)
        });
        let board = demo.as_ref().or(s.board.as_ref());
        let age = board.map(|b| now.saturating_sub(b.fetched_at));
        let message: Option<&str> = if c.demo {
            None
        } else if c.url().is_none() {
            Some("Zadejte platný název, CIS ID nebo GTFS ID")
        } else if !credentials::current().is_bound("golemio") {
            Some("Přiřaďte účet Golemio v nastavení widgetu")
        } else if age.is_some_and(|a| !(0..core::EXPIRE_SECONDS).contains(&a)) {
            Some("Data jsou příliš stará – čekám na aktualizaci")
        } else if board.is_none() {
            Some(s.error.as_deref().unwrap_or("Načítám odjezdy…"))
        } else {
            None
        };
        let row_height = (h - 160.) / core::ROWS as f32;
        if let Some(msg) = message {
            draws.push(label(
                35.,
                160.,
                w - 70.,
                120.,
                msg,
                36,
                WHITE,
                TextAlign::Center,
                true,
            ));
        } else if let Some(b) = board {
            let filters = if c.demo { Config::default() } else { c.clone() };
            let effective_now = now;
            let rows = core::visible(b, &filters, effective_now, core::ROWS);
            if rows.is_empty() {
                draws.push(label(
                    35.,
                    160.,
                    w - 70.,
                    120.,
                    core::empty_reason(b, &filters, effective_now),
                    36,
                    WHITE,
                    TextAlign::Center,
                    true,
                ));
                let future = b
                    .departures
                    .iter()
                    .filter(|d| d.predicted >= effective_now)
                    .count();
                let diag = format!(
                    "API: {} · budoucí: {} · zrušené: {} · neplatné: {}",
                    b.total_received, future, b.canceled, b.skipped
                );
                draws.push(label(
                    35.,
                    278.,
                    w - 70.,
                    42.,
                    diag,
                    24,
                    MUTED,
                    TextAlign::Center,
                    false,
                ));
            }
            for (i, d) in rows.iter().enumerate() {
                let y = 104. + i as f32 * row_height;
                draws.push(Draw::rect(26., y + 5., 108., row_height - 10., color(d)));
                draws.push(label(
                    32.,
                    y + 5.,
                    96.,
                    row_height - 10.,
                    &d.line,
                    38,
                    WHITE,
                    TextAlign::Center,
                    true,
                ));
                let stop = if d.stop_name.is_empty() {
                    d.stop_id.as_str()
                } else {
                    d.stop_name.as_str()
                };
                let detail = if c.demo {
                    "Ilustrační spoj".into()
                } else if d.platform.is_empty() {
                    stop.to_owned()
                } else {
                    format!("{stop} · stan. {}", d.platform)
                };
                draws.push(label(
                    156.,
                    y + 1.,
                    w - 530.,
                    row_height * 0.56,
                    &d.headsign,
                    34,
                    WHITE,
                    TextAlign::Left,
                    true,
                ));
                draws.push(label(
                    156.,
                    y + row_height * 0.55,
                    w - 530.,
                    row_height * 0.40,
                    detail,
                    19,
                    MUTED,
                    TextAlign::Left,
                    false,
                ));
                let delay = d.delay_seconds.map_or_else(
                    || "—".into(),
                    |sec| {
                        let mins = sec / 60;
                        if mins > 0 {
                            format!("+{mins} min")
                        } else if mins < 0 {
                            format!("{mins} min")
                        } else {
                            "0 min".into()
                        }
                    },
                );
                draws.push(label(
                    w - 350.,
                    y,
                    120.,
                    row_height,
                    delay,
                    27,
                    MUTED,
                    TextAlign::Right,
                    false,
                ));
                let when = core::countdown(d.predicted, effective_now);
                let when = if !d.realtime {
                    format!("~{when}")
                } else {
                    when
                };
                draws.push(label(
                    w - 208.,
                    y,
                    182.,
                    row_height,
                    when,
                    41,
                    if d.predicted.saturating_sub(effective_now) < 180 {
                        AMBER
                    } else {
                        WHITE
                    },
                    TextAlign::Right,
                    true,
                ));
                draws.push(Draw::rect(26., y + row_height - 1., w - 52., 1., RULE));
            }
        }
        let (footer, tone) = if c.demo {
            ("DEMO — fiktivní odjezdy".to_owned(), AMBER)
        } else if let Some(err) = s.error.as_deref() {
            (
                if age.is_some() {
                    format!("Stará data · {err}")
                } else {
                    err.to_owned()
                },
                AMBER,
            )
        } else if let Some(a) = age {
            if a >= core::STALE_SECONDS || a < 0 {
                ("STARÁ DATA".to_owned(), AMBER)
            } else {
                (
                    format!(
                        "Golemio · {} spojů · před {a} s",
                        board.map_or(0, |b| b.total_received)
                    ),
                    GREEN,
                )
            }
        } else {
            ("PID · čekám na data".to_owned(), MUTED)
        };
        draws.push(label(
            26.,
            h - 47.,
            w * 0.52,
            36.,
            footer,
            20,
            tone,
            TextAlign::Left,
            true,
        ));
        draws.push(label(
            w * 0.54,
            h - 47.,
            w * 0.46 - 26.,
            36.,
            "~ jízdní řád  ·  — neznámé  ·  v0.1.6",
            18,
            MUTED,
            TextAlign::Right,
            false,
        ));
    });
    let _ = render_ui(
        viewport.width,
        viewport.height,
        canvas(props!(width:viewport.width,height:viewport.height), draws),
    );
    request_frame_after(1000);
}
