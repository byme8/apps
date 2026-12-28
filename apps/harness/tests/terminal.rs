#![cfg(target_os = "macos")]

mod hidden;

use std::fs;
use std::time::{Duration, Instant};

use hidden::{App, are_gone};

const SOON: Duration = Duration::from_secs(5);
const LIMIT: Duration = Duration::from_secs(20);
const LOOK_AGAIN: Duration = Duration::from_millis(50);
const TYPE: &str = "(text) => { \
    const field = document.querySelector('[data-shell] textarea'); field.focus(); \
    document.execCommand('insertText', false, text); }";
const SCREEN: &str = "document.querySelector('[data-shell] .xterm-rows')?.innerText\
    .replaceAll('\\u00a0', ' ')";
const DRAW_UNSEEN: &str = "window.requestAnimationFrame = \
    (draw) => setTimeout(() => draw(performance.now()), 16)";
const JOBS: [&str; 5] = [
    "sleep 9871 & echo $! > job-0",
    "sleep 9872 & echo $! > job-1; disown",
    "nohup sleep 9873 > /dev/null 2>&1 & echo $! > job-2",
    "(sleep 9874 & echo $! > job-3)",
    "sh -c 'trap \"\" HUP TERM; echo $$ > job-4; sleep 9875; sleep 9876'",
];

fn shows(app: &mut App, words: &str) {
    app.until(&format!("!!{SCREEN}?.includes('{words}')"));
}

fn enters(app: &mut App, line: &str) {
    let line = line.replace('\\', "\\\\").replace('\'', "\\'");
    app.eval(&format!("({TYPE})('{line}')"));
    app.eval(&act("{ kind: 'type', text: '\\r', isBinary: false }"));
}

fn act(act: &str) -> String {
    let thread = "Number(document.querySelector('[role=treeitem][aria-selected=true]')\
                  .dataset.row.slice(2))";
    let intent = format!("{{ kind: 'terminal', thread: {thread}, act: {act} }}");
    format!("window.__TAURI_INTERNALS__.invoke('intend', {{ intent: {intent} }})")
}

fn opens_shell(app: &mut App) {
    app.eval(DRAW_UNSEEN);
    app.eval("document.querySelector('button[aria-label=Terminal]').click()");
    app.until("!!document.activeElement?.closest('[data-shell]')");
    shows(app, "% ");
}

fn starts_jobs(app: &mut App) -> Vec<u32> {
    for job in JOBS {
        enters(app, job);
    }
    let end = Instant::now() + LIMIT;
    let files = (0..JOBS.len()).map(|job| app.project().join(format!("job-{job}")));
    let pid_in = |file| loop {
        let said = fs::read_to_string(&file).unwrap_or_default();
        if let Ok(pid) = said.trim().parse() {
            break pid;
        }
        assert!(Instant::now() < end, "the job never started: {file:?}");
        std::thread::sleep(LOOK_AGAIN);
    };
    files.map(pid_in).collect()
}

fn opens_settings(app: &mut App) {
    app.order("key cmd+,");
    let end = Instant::now() + LIMIT;
    loop {
        app.order("in settings eval document.title");
        let title = app.hear("", SOON);
        if title.as_deref() == Some("eval \"Harness Settings\"") {
            return;
        }
        assert!(Instant::now() < end, "the settings never came");
        std::thread::sleep(LOOK_AGAIN);
    }
}

#[test]
fn a_shell_is_shown_over_the_channel_of_the_window_and_stops_a_flood() {
    let mut app = App::start();
    opens_shell(&mut app);
    enters(&mut app, "seq 90000; echo all-$((1+1))-done");
    shows(&mut app, "90000");
    shows(&mut app, "all-2-done");

    enters(&mut app, "yes");
    shows(&mut app, "y\\ny\\ny");
    std::thread::sleep(Duration::from_secs(2));
    app.eval(&act("{ kind: 'type', text: '\\x03', isBinary: false }"));
    app.until(&format!("/\\n% *\\s*$/.test({SCREEN})"));
    enters(&mut app, "clear; echo after-$((2+2))");
    shows(&mut app, "after-4");
}

#[test]
fn a_shell_goes_on_when_the_page_dies() {
    let mut app = App::start();
    opens_shell(&mut app);
    enters(&mut app, "echo kept-$((3+3))");
    shows(&mut app, "kept-6");
    app.eval("window.isOld = true");
    app.order("pid");
    let pid = app.hear("pid", SOON).and_then(|pid| pid.parse().ok());
    let pid: libc::pid_t = pid.expect("the process of the page");
    assert!(pid > 1);
    // SAFETY: kill takes plain integers; the pid is the web view of the app this test started.
    unsafe { libc::kill(pid, libc::SIGKILL) };
    std::thread::sleep(Duration::from_millis(500));

    app.until("!window.isOld && !!document.querySelector('[data-shell] textarea')");
    app.eval("document.querySelector('button[aria-label=Terminal]').click()");
    app.until("!document.querySelector('[data-shell]')");
    opens_shell(&mut app);
    shows(&mut app, "kept-6");
    enters(&mut app, "echo again-$((4+4))");
    shows(&mut app, "again-8");
}

#[test]
fn a_quit_from_another_window_ends_the_jobs_of_a_shell() {
    let mut app = App::start_with(&[]);
    opens_shell(&mut app);
    let jobs = starts_jobs(&mut app);
    opens_settings(&mut app);

    app.order("in settings key cmd+q");

    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
    assert!(are_gone(&jobs), "{jobs:?}");
}

#[test]
fn a_killed_app_ends_the_jobs_of_a_shell() {
    let mut app = App::start_with(&[]);
    opens_shell(&mut app);
    let jobs = starts_jobs(&mut app);
    opens_settings(&mut app);

    app.kill();

    assert!(are_gone(&jobs), "{jobs:?}");
}

#[test]
fn closing_the_settings_leaves_the_shell_its_focus() {
    let mut app = App::start();
    opens_shell(&mut app);
    opens_settings(&mut app);

    app.order("in settings key cmd+w");
    app.until("!!document.activeElement?.closest('[data-shell]')");
    enters(&mut app, "echo still-$((5+5))");
    shows(&mut app, "still-10");
    app.order("key cmd+w");
    app.order("key cmd+,");

    assert_eq!(app.hear("quit", Duration::from_secs(1)), None);
    shows(&mut app, "still-10");
    assert!(!app.is_on_screen());
}

#[test]
fn a_quit_from_the_settings_asks_in_the_main_window_and_can_be_cancelled() {
    let mut app = App::start_with(&[]);
    let answer = |name: &str| {
        format!(
            "[...document.querySelectorAll('[role=alertdialog] button')]\
             .find((one) => one.textContent === '{name}').click()"
        )
    };
    app.say("steps slow");
    app.until("!!document.querySelector('[aria-label$=Working]')");
    opens_settings(&mut app);

    app.order("in settings key cmd+q");
    app.until("!!document.querySelector('[role=alertdialog]')");
    assert!(app.hear("come forward", SOON).is_some());
    app.eval(&answer("Cancel"));
    assert!(app.hear("refuse quit", SOON).is_some());
    opens_settings(&mut app);

    app.order("in settings key cmd+q");
    app.until("!!document.querySelector('[role=alertdialog]')");
    app.eval(&answer("Stop and quit"));
    assert_eq!(app.hear("quit", SOON).as_deref(), Some("User"));
    assert_eq!(app.ended(), Some(0));
}
