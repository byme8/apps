use super::age::epoch;
use super::fake::thread;
use super::{Snippet, ThreadState, ago, compose, group};

fn snippet(text: &str, lines: Option<(u32, u32)>, old_side: bool) -> Snippet {
    Snippet {
        path: "src/main.rs".into(),
        old_side,
        lines,
        text: text.into(),
        ..Snippet::default()
    }
}

fn file(text: &str) -> Vec<String> {
    text.lines().map(String::from).collect()
}

#[test]
fn with_context_keeps_the_exact_selection_and_the_text_around_it() {
    let lines = file("# Title\nSome intro.\nThe key sentence here.\nMore text.");
    let s = snippet("", Some((3, 3)), false).with_context(&lines, (2, 4), (2, 7));
    assert_eq!(s.text, "key");
    assert_eq!(s.before, "# Title\nSome intro.\nThe ");
    assert_eq!(s.after, " sentence here.\nMore text.");
}

#[test]
fn with_context_cuts_each_side_at_64_characters_and_marks_the_cut() {
    let long = "x".repeat(100);
    let lines = file(&format!("{long}\nmid\n{long}"));
    let s = snippet("", Some((2, 2)), false).with_context(&lines, (1, 0), (1, 3));
    assert_eq!(s.text, "mid");
    assert_eq!(s.before, format!("\u{2026}{}\n", "x".repeat(63)));
    assert_eq!(s.after, format!("\n{}\u{2026}", "x".repeat(63)));
}

#[test]
fn compose_marks_the_cited_text_inside_its_context() {
    let lines = file("one two three");
    let s = snippet("", Some((1, 1)), false).with_context(&lines, (0, 4), (0, 7));
    let message = compose(&s, "Why two?");
    assert_eq!(
        message,
        "In `src/main.rs`, line 1 (the cited text is between \u{27e6} and \u{27e7}, with the text around it):\n\n```rs\none \u{27e6}two\u{27e7} three\n```\n\nWhy two?\n"
    );
}

#[test]
fn compose_quotes_the_lines_and_appends_the_comment() {
    let message = compose(
        &snippet("let a = 1;\n", Some((3, 4)), false),
        "  Rename a.  ",
    );
    assert_eq!(
        message,
        "In `src/main.rs`, lines 3-4:\n\n```rs\nlet a = 1;\n```\n\nRename a.\n"
    );
}

#[test]
fn compose_names_a_single_line_and_the_old_side() {
    let message = compose(&snippet("x", Some((7, 7)), true), "Why?");
    assert!(message.starts_with("In `src/main.rs`, line 7 (old version):"));
}

#[test]
fn compose_fences_code_that_holds_backticks_with_a_longer_fence() {
    let message = compose(&snippet("```\ncode\n```", None, false), "Fix");
    assert!(message.starts_with("In `src/main.rs`:\n\n````rs\n```\ncode\n```\n````\n"));
}

#[test]
fn group_orders_projects_and_their_threads_by_the_latest_change() {
    let groups = group(vec![
        thread("Core", "a", 100, ThreadState::Idle),
        thread("Git", "b", 300, ThreadState::Running),
        thread("Core", "c", 200, ThreadState::Waiting),
    ]);
    let shape: Vec<(&str, Vec<&str>)> = groups
        .iter()
        .map(|g| {
            let ids = g.threads.iter().map(|t| t.id.as_str()).collect();
            (g.project.as_str(), ids)
        })
        .collect();
    assert_eq!(shape, vec![("Git", vec!["b"]), ("Core", vec!["c", "a"])]);
}

#[test]
fn epoch_reads_t3_timestamps_and_ago_words_the_age() {
    assert_eq!(epoch("1970-01-02T00:00:01.500Z"), Some(86_401));
    assert_eq!(epoch("2026-12-06T07:40:00.000Z"), Some(1_796_542_800));
    assert_eq!(epoch("not a time"), None);
    assert_eq!(ago(1000, 1030), "just now");
    assert_eq!(ago(0, 7 * 60), "7 min ago");
    assert_eq!(ago(0, 5 * 3600), "5 h ago");
    assert_eq!(ago(0, 30 * 3600), "yesterday");
    assert_eq!(ago(0, 3 * 86_400), "3 days ago");
}
