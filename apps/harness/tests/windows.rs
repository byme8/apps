#![cfg(target_os = "macos")]

mod hidden;

use std::fs;
use std::time::{Duration, Instant};

use hidden::{App, marked};

const SOON: Duration = Duration::from_secs(5);
const LOOK_AGAIN: Duration = Duration::from_millis(50);
const LIMIT: Duration = Duration::from_secs(20);
const CONSOLE_WIDTH: f64 = 460.0;
const GAP: f64 = 12.0;
const MAIN_IS_THERE: &str = "!!document.querySelector('[aria-label=Message]')";
const IS_SETTINGS: &str = "document.title + !!document.querySelector('main')";

fn intended(intent: &str) -> String {
    format!("window.__TAURI_INTERNALS__.invoke('intend', {{ intent: {intent} }})")
}

fn intend(app: &mut App, intent: &str) {
    app.order(&format!("eval {}", intended(intent)));
}

fn asked_in(app: &mut App, window: &str, script: &str) -> Option<String> {
    let (script, mark) = marked(script);
    app.order(&format!("in {window} eval {script}"));
    loop {
        let said = app.hear("", SOON)?;
        if said.starts_with("no window") {
            return None;
        }
        let answer = said
            .strip_prefix("eval ")
            .map(|said| said.trim_matches('"'));
        if let Some(answer) = answer.and_then(|answer| answer.strip_prefix(&mark)) {
            return Some(answer.to_string());
        }
    }
}

fn until_in(app: &mut App, window: &str, script: &str, expected: Option<&str>) {
    let end = Instant::now() + LIMIT;
    while asked_in(app, window, script).as_deref() != expected {
        assert!(Instant::now() < end, "never came true: {script}");
        std::thread::sleep(LOOK_AGAIN);
    }
}

fn is_open(app: &mut App) {
    until_in(app, "settings", IS_SETTINGS, Some("Harness Settingstrue"));
}

fn opens_settings(app: &mut App) {
    intend(app, "{ kind: 'openSettings' }");
    is_open(app);
}

fn is_gone(app: &mut App, window: &str) {
    until_in(app, window, "1", None);
    app.until(MAIN_IS_THERE);
}

fn place_of(app: &mut App, window: &str) -> Vec<f64> {
    app.order(&format!("in {window} place"));
    let place = app.hear("place", SOON).expect("its place");
    let numbers = place.split(' ').map(str::parse);
    numbers.collect::<Result<_, _>>().expect("four numbers")
}

fn kills_page_of(app: &mut App, window: &str) {
    app.order(&format!("in {window} pid"));
    let pid = app.hear("pid", SOON).and_then(|pid| pid.parse().ok());
    let pid: libc::pid_t = pid.expect("the process of the page");
    assert!(pid > 1);
    until_in(app, window, "(window.isOld = true)", Some("true"));
    // SAFETY: kill takes plain integers; the pid is a web view of the app this test started.
    unsafe { libc::kill(pid, libc::SIGKILL) };
    std::thread::sleep(Duration::from_millis(500));
    let is_new = "!window.isOld && !!document.querySelector('main')";
    until_in(app, window, is_new, Some("true"));
}

#[test]
fn the_window_opens_at_1280_by_800_and_is_at_least_480_by_360() {
    let mut app = App::start();
    let place = place_of(&mut app, "main");
    assert!((place[2] - 1280.0).abs() <= 1.0, "{place:?}");
    assert!((place[3] - 800.0).abs() <= 1.0, "{place:?}");
    app.order("in main least");
    let least = app.hear("least", SOON);
    assert_eq!(least.as_deref(), Some("480 360"));
}

#[test]
fn the_top_row_asks_to_drag_and_to_zoom_and_its_buttons_do_not() {
    let mut app = App::start();
    let spies = "(() => { const { fetch } = window; window.asked = []; \
                 window.fetch = (to, ...rest) => { const [name] = /(drag|zoom)$/.exec(to) ?? []; \
                 return name ? (window.asked.push(name), new Promise(() => {})) \
                 : fetch(to, ...rest); }; \
                 window.told = (on, kind, x, buttons) => on.dispatchEvent(new MouseEvent(kind, \
                 { bubbles: true, button: 0, buttons, clientX: x, clientY: 20 })); \
                 window.pull = (on) => { told(on, 'mousedown', 500, 1); told(on, 'mousemove', 502, 1); \
                 told(on, 'mousemove', 520, 1); told(on, 'mousemove', 540, 1); \
                 told(on, 'mouseup', 540, 0) }; })()";
    app.eval(spies);
    let bars = app.eval("document.querySelectorAll('[data-title-bar]').length");
    assert_eq!(bars, "2", "the sidebar's head and the top row");
    app.eval("document.querySelectorAll('[data-title-bar]').forEach(pull)");
    assert_eq!(app.eval("window.asked.splice(0).join()"), "drag,drag");
    app.eval("document.querySelectorAll('[data-title-bar]').forEach((bar) => told(bar, 'dblclick', 500, 0))");
    assert_eq!(app.eval("window.asked.splice(0).join()"), "zoom,zoom");
    let on_button = "((button) => { pull(button); told(button, 'dblclick', 500, 0); })";
    let button = "document.querySelector('main [data-title-bar] button:not([data-drags])')";
    app.until(&format!("!!{button}"));
    app.eval(&format!("{on_button}({button})"));
    assert_eq!(app.eval("window.asked.length"), "0");
}

#[test]
fn a_second_window_opens_and_closes_without_being_seen_or_ending_the_app() {
    let mut app = App::start();
    for _ in 0..2 {
        opens_settings(&mut app);
        app.order("in settings state");
        let state = app.hear("state", SOON).expect("its state");
        assert!(state.starts_with("visible=false"), "{state}");
        assert!(state.contains("active=false"), "{state}");
        assert!(!app.is_on_screen());

        intend(&mut app, "{ kind: 'openSettings' }");
        let came = app.hear("settings come forward", SOON);
        assert!(came.is_some(), "a window that is there comes forward");

        app.order("in settings close");
        is_gone(&mut app, "settings");
    }
    app.order("close");
    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
}

#[test]
fn the_menu_opens_the_settings_and_its_keys_close_only_them() {
    let mut app = App::start();
    app.order("menu Settings\u{2026}");
    is_open(&mut app);
    app.order("in settings key cmd+,");
    assert!(app.hear("settings come forward", SOON).is_some());
    app.order("in settings key cmd+w");
    is_gone(&mut app, "settings");

    app.order("key cmd+,");
    is_open(&mut app);
    app.order(&format!(
        "in settings eval {}",
        intended("{ kind: 'closeWindow' }")
    ));
    is_gone(&mut app, "settings");
}

#[test]
fn the_app_ends_with_its_other_window_open() {
    let mut app = App::start();
    opens_settings(&mut app);
    app.order("in settings key cmd+q");
    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
}

#[test]
fn a_second_window_may_not_do_what_only_the_main_one_may() {
    let mut app = App::start();
    opens_settings(&mut app);
    let asks = "(window.said = '', window.__TAURI_INTERNALS__.invoke('watch_terminal', {}) \
                .catch((problem) => { window.said = problem }))";
    asked_in(&mut app, "settings", asks);
    let is_refused = "window.said.includes('watch_terminal not allowed')";
    until_in(&mut app, "settings", is_refused, Some("true"));
}

#[test]
fn a_second_window_that_fails_three_times_leaves_the_thread_of_the_main_one() {
    let mut app = App::start();
    opens_settings(&mut app);
    for _ in 0..3 {
        kills_page_of(&mut app, "settings");
    }
    app.until(MAIN_IS_THERE);
    let has_note = "document.body.textContent.includes('The window failed')";
    assert_eq!(app.eval(has_note), "false");
    assert!(!app.is_on_screen());
}

#[test]
fn dark_is_worn_by_both_windows_and_kept_for_every_app() {
    let mut app = App::start();
    opens_settings(&mut app);
    let is_light = "matchMedia('(prefers-color-scheme: light)').matches";
    let light = "{ kind: 'settings', act: { kind: 'appearance', appearance: 'light' } }";
    app.order(&format!("in settings eval {}", intended(light)));
    app.until(is_light);
    let dark = "{ kind: 'settings', act: { kind: 'appearance', appearance: 'dark' } }";
    app.order(&format!("in settings eval {}", intended(dark)));
    let is_dark = "matchMedia('(prefers-color-scheme: dark)').matches";
    app.until(is_dark);
    until_in(&mut app, "settings", is_dark, Some("true"));
    let end = Instant::now() + LIMIT;
    while fs::read_to_string(app.appearance_file()).ok().as_deref() != Some("dark") {
        assert!(Instant::now() < end, "dark is not kept");
        std::thread::sleep(LOOK_AGAIN);
    }

    fs::write(app.appearance_file(), "light").expect("another app writes");
    app.until(is_light);
    until_in(&mut app, "settings", is_light, Some("true"));
}

#[test]
fn the_console_stands_beside_harness_and_closes_alone() {
    let mut app = App::start_with(&[]);
    let is_console = "document.title + !!document.querySelector('main')";
    until_in(&mut app, "console", is_console, Some("Agent consoletrue"));
    assert!(!app.is_on_screen());

    let [console, main] = ["console", "main"].map(|window| place_of(&mut app, window));
    assert_eq!(console[2].to_bits(), CONSOLE_WIDTH.to_bits());
    assert!((console[0] + CONSOLE_WIDTH + GAP - main[0]).abs() <= 1.0);
    assert!((console[1] - main[1]).abs() <= 1.0, "{console:?} {main:?}");
    assert!((console[3] - main[3]).abs() <= 1.0, "{console:?} {main:?}");

    app.order("in console key cmd+w");
    is_gone(&mut app, "console");
    app.order("close");
    assert_eq!(app.ended(), Some(0));
}

#[test]
fn the_app_ends_with_the_console_open() {
    let mut app = App::start_with(&[]);
    until_in(&mut app, "console", "document.title", Some("Agent console"));
    app.order("close");
    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
}
