use super::*;

fn url(text: &str) -> String {
    match build(CommandKind::Url, text, "") {
        Target::Url { url } => url,
        other => panic!("not a url: {other:?}"),
    }
}

// TEST_POINT: a bare host gets https
#[test]
fn bare_host_gets_https() {
    assert_eq!(url("github.com"), "https://github.com");
}

// TEST_POINT: local addresses get http, not https
#[test]
fn localhost_gets_http() {
    assert_eq!(url("localhost:3000"), "http://localhost:3000");
}

// TEST_POINT: addresses that already carry a scheme are left alone
#[test]
fn existing_scheme_is_kept() {
    assert_eq!(url("mailto:a@b.c"), "mailto:a@b.c");
    assert_eq!(url("https://x.y"), "https://x.y");
}

// TEST_POINT: a quoted program path with spaces is split from its arguments
#[test]
fn quoted_program_is_split() {
    assert_eq!(
        build(
            CommandKind::Program,
            "\"C:\\Program Files\\app.exe\" --new  x",
            ""
        ),
        Target::Program {
            path: "C:\\Program Files\\app.exe".into(),
            args: "--new  x".into()
        }
    );
    assert_eq!(
        build(CommandKind::Program, "notepad.exe", ""),
        Target::Program {
            path: "notepad.exe".into(),
            args: String::new()
        }
    );
}

// TEST_POINT: describe re-quotes a program so editing reproduces the same target
#[test]
fn describe_round_trips_program() {
    let target = Target::Program {
        path: "C:\\a b\\app.exe".into(),
        args: "-x".into(),
    };
    let (kind, text) = describe(&target);
    assert_eq!(build(kind, &text, display_of(&target)), target);
}

// TEST_POINT: a status target keeps its line and display through describe, display_of and build
#[test]
fn describe_round_trips_status() {
    let target = Target::Status {
        line: "echo {\"a\":1}".into(),
        display: "{a}%".into(),
    };
    let (kind, text) = describe(&target);
    assert_eq!(kind, CommandKind::Status);
    assert_eq!(build(kind, &text, display_of(&target)), target);
}
