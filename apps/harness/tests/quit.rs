#![cfg(target_os = "macos")]

mod hidden;

use std::time::{Duration, Instant};

use hidden::{App, are_gone};

const SOON: Duration = Duration::from_secs(5);
const AT_ONCE: Duration = Duration::from_secs(2);
const LONGEST_LOGOUT: Duration = Duration::from_secs(12);
const A_WHILE: Duration = Duration::from_secs(1);

fn ends_by(order: &str, by: &str) {
    let mut app = App::start();
    let helpers = app.helpers();
    assert!(helpers.len() >= 2, "a server and its guard: {helpers:?}");

    app.eval("document.querySelector('[aria-label=Message]').focus()");
    let begun = Instant::now();
    app.order(order);

    assert_eq!(app.hear("quit", SOON).as_deref(), Some(by));
    assert_eq!(app.ended(), Some(0));
    assert!(begun.elapsed() < AT_ONCE, "{:?}", begun.elapsed());
    assert!(are_gone(&helpers));
}

#[test]
fn the_dock_and_logging_out_end_the_app_through_the_desk() {
    ends_by("terminate", "System");
}

#[test]
fn the_red_button_ends_the_app_through_the_desk() {
    ends_by("close", "User");
}

#[test]
fn the_menu_ends_the_app_through_the_desk() {
    ends_by("menu Quit Harness", "User");
}

#[test]
fn the_key_of_the_menu_ends_the_app_through_the_desk() {
    ends_by("key cmd+q", "User");
}

fn two_at_work() -> (App, Vec<u32>) {
    let mut app = App::start();
    let helpers = app.helpers();
    assert!(helpers.len() >= 2, "a server and its guard: {helpers:?}");
    app.say("steps slow");
    app.eval("document.querySelector('[data-sidebar] [aria-label=\"New thread\"]').click()");
    app.until("document.querySelectorAll('[data-row^=\"t:\"]').length === 2");
    app.say("steps slow");
    app.until("document.querySelectorAll('[data-row^=\"t:\"][aria-label$=Working]').length === 2");
    (app, helpers)
}

fn asks_by(order: &str, by: &str) {
    let (mut app, helpers) = two_at_work();
    let answer = |name: &str| {
        format!(
            "[...document.querySelectorAll('[role=alertdialog] button')].find((one) => one.textContent === '{name}').click()"
        )
    };
    for _ in 0..2 {
        app.order(order);
        app.until("document.querySelectorAll('[role=alertdialog] li').length === 2");
        assert_eq!(app.hear("quit", Duration::ZERO), None);
        app.eval(&answer("Cancel"));
        app.until("!document.querySelector('[role=alertdialog]')");
        assert!(app.hear("refuse quit", SOON).is_some());
        app.until("document.querySelectorAll('[aria-label$=Working]').length === 2");
    }

    app.order(order);
    app.until("!!document.querySelector('[role=alertdialog]')");
    app.eval(&answer("Stop and quit"));

    assert_eq!(app.hear("quit", SOON).as_deref(), Some(by));
    assert_eq!(app.ended(), Some(0));
    assert!(are_gone(&helpers));
}

#[test]
fn the_dock_and_logging_out_ask_while_threads_work() {
    asks_by("terminate", "System");
}

#[test]
fn the_red_button_asks_while_threads_work() {
    asks_by("close", "User");
}

#[test]
fn the_menu_asks_while_threads_work() {
    asks_by("menu Quit Harness", "User");
}

#[test]
fn the_key_of_the_menu_asks_while_threads_work() {
    asks_by("key cmd+q", "User");
}

#[test]
fn a_killed_app_with_two_threads_at_work_leaves_no_process() {
    let (mut app, helpers) = two_at_work();

    app.kill();

    assert!(are_gone(&helpers));
}

#[test]
fn a_killed_app_leaves_no_process() {
    let mut app = App::start();
    let helpers = app.helpers();
    assert!(helpers.len() >= 2, "a server and its guard: {helpers:?}");

    app.kill();

    assert!(are_gone(&helpers));
}

#[test]
fn a_web_view_that_died_comes_back() {
    let mut app = App::start();
    app.eval("window.isOld = true");
    app.order("pid");
    let pid = app.hear("pid", SOON).and_then(|pid| pid.parse().ok());
    let pid: libc::pid_t = pid.expect("the process of the page");
    assert!(pid > 1);

    // SAFETY: kill takes plain integers; the pid is the web view of the app this test started.
    unsafe { libc::kill(pid, libc::SIGKILL) };

    std::thread::sleep(Duration::from_millis(500));
    app.until("!window.isOld && !!document.querySelector('[aria-label=Message]')");
    assert!(!app.is_on_screen());
}

#[test]
fn cmd_w_leaves_the_main_window_and_the_app_as_they_are() {
    let mut app = App::start();
    app.eval("document.querySelector('[aria-label=Message]').focus()");
    app.order("key cmd+w");
    app.hear("key", SOON).expect("the key was pressed");
    app.order("menu Close Window");
    let does = app.hear("chose", SOON).expect("an item of the menu");
    assert_ne!(does, "performClose:");

    assert_eq!(app.hear("quit", A_WHILE), None);
    assert_eq!(app.eval("document.activeElement.tagName"), "TEXTAREA");
}

fn with_a_page_that_never_rests() -> (App, u32) {
    let mut app = App::start();
    app.show_page("<script>addEventListener('message', () => { for (;;) {} })</script>");
    app.until("!document.querySelector('[aria-label=Stop]')");
    app.say("edit");
    app.until("document.body.innerText.includes('Allow this change?')");
    app.order("pid");
    let pid = app.hear("pid", SOON).and_then(|pid| pid.parse().ok());
    app.order(
        "eval setTimeout(() => document.querySelector('iframe').contentWindow.postMessage(1, '*'))",
    );
    std::thread::sleep(A_WHILE);
    app.order("eval 'awake'");
    let awake = app.hear("eval \"awake", A_WHILE);
    assert_eq!(awake, None, "the page still answers");
    (app, pid.expect("the process of the page"))
}

#[test]
fn a_logout_does_not_wait_for_a_page_that_never_rests() {
    let (mut app, page) = with_a_page_that_never_rests();
    let begun = Instant::now();
    app.order("terminate");

    let asked = app.hear("ask", SOON).expect("a native question");
    assert!(asked.starts_with("Quit Harness? | These threads are still working."));
    assert!(asked.ends_with("| Stop and quit, Cancel"), "{asked}");
    assert_eq!(app.hear("quit", LONGEST_LOGOUT).as_deref(), Some("System"));
    assert_eq!(app.ended(), Some(0));
    assert!(begun.elapsed() < LONGEST_LOGOUT, "{:?}", begun.elapsed());
    assert!(are_gone(&[page]));
}

#[test]
fn the_native_question_is_answered_like_the_one_in_the_window() {
    let (mut app, _) = with_a_page_that_never_rests();
    app.order("terminate");
    app.hear("ask", SOON).expect("a native question");
    app.order("answer no");
    assert_eq!(app.hear("refuse", SOON).as_deref(), Some("quit"));

    app.order("menu Quit Harness");
    app.hear("ask", SOON).expect("a native question again");
    app.order("answer yes");
    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
}
