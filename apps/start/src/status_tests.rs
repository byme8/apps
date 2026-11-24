use std::time::Duration;

use super::*;

const HEADSET: &str = r#"{"devices":[{"battery":{"level":100,"status":"BATTERY_CHARGING"}}]}"#;
const WAIT: Duration = Duration::from_secs(15);

fn result(line: &str, display: &str) -> StatusResult {
    let run = run(line, display);
    run.rx
        .recv_timeout(WAIT)
        .expect("status run produced no result")
}

// TEST_POINT: the headset example fills placeholders from nested objects and arrays
#[test]
fn render_fills_json_paths() {
    assert_eq!(
        render(
            "{devices.0.battery.level}% · {devices.0.battery.status}",
            HEADSET
        ),
        "100% · BATTERY_CHARGING"
    );
}

// TEST_POINT: output that is not JSON shows its first non-empty line
#[test]
fn render_plain_output_uses_first_line() {
    assert_eq!(render("{a}", "\n  \n hello \nsecond\n"), "hello");
}

// TEST_POINT: a path missing from the JSON renders as a question mark
#[test]
fn render_missing_path_is_question_mark() {
    assert_eq!(render("v={devices.5.x}", HEADSET), "v=?");
}

// TEST_POINT: an empty display with JSON output falls back to the first line
#[test]
fn render_empty_display_uses_first_line() {
    assert_eq!(render("  ", "{\"a\":1}\n"), "{\"a\":1}");
}

// TEST_POINT: JSON output through a real shell is rendered into Text
#[test]
fn run_json_echo_gives_text() {
    let line = if cfg!(windows) {
        "echo {\"a\":{\"b\":\"hi\"}}"
    } else {
        "printf '%s\\n' '{\"a\":{\"b\":\"hi\"}}'"
    };
    assert_eq!(result(line, "{a.b}!"), StatusResult::Text("hi!".into()));
}

// TEST_POINT: a successful run without the requested value reports which path is missing
#[test]
fn run_missing_value_names_the_path() {
    let line = if cfg!(windows) {
        "echo {\"a\":1}"
    } else {
        "printf '%s\\n' '{\"a\":1}'"
    };
    assert_eq!(
        result(line, "{b.c}"),
        StatusResult::Error("No value for b.c".into())
    );
}

// TEST_POINT: a failing command reports its exit code and first stderr line
#[test]
fn run_failure_reports_exit_code_and_stderr() {
    let line = if cfg!(windows) {
        "echo oops 1>&2 & exit 1"
    } else {
        "echo oops 1>&2; exit 1"
    };
    assert_eq!(
        result(line, ""),
        StatusResult::Error("Exit code 1: oops".into())
    );
}

// TEST_POINT: a quoted executable path at the start of the line is run as typed
#[test]
fn run_quoted_exe_path() {
    let line = if cfg!(windows) {
        "\"C:\\Windows\\System32\\cmd.exe\" /c echo {\"a\":1}"
    } else {
        "\"/bin/sh\" -c 'printf \"%s\\n\" \"{\\\"a\\\":1}\"'"
    };
    assert_eq!(result(line, "{a}"), StatusResult::Text("1".into()));
}
