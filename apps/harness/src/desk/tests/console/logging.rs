use serde_json::json;

use super::AtConsole;
use crate::thread::citation::{Citation, Source};
use crate::thread::cited_message::compose;

fn heard(at: &mut AtConsole, what: serde_json::Value) -> String {
    at.hears(Some(what), &json!({ "inTurn": true }));
    at.lines().pop().expect("a line")
}

#[test]
fn what_comes_from_harness_is_a_line() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    let ended = |how: &str| json!({ "kind": "ended", "how": how });
    for (what, line) in [
        (json!({ "kind": "stop" }), "Stop was pressed."),
        (
            json!({ "kind": "answer", "asked": "Edit it?", "choice": "Allow" }),
            "Edit it? Answered \u{201C}Allow\u{201D}.",
        ),
        (
            json!({ "kind": "reply", "asked": "Which?", "answers": ["One", "Two"] }),
            "Which? Answered \u{201C}One\u{201D}, \u{201C}Two\u{201D}.",
        ),
        (
            json!({ "kind": "reply", "asked": "Which?", "answers": null }),
            "Which? Declined to answer.",
        ),
        (
            json!({ "kind": "option", "name": "Model", "value": "Large" }),
            "Model set to Large.",
        ),
        (
            json!({ "kind": "message", "text": "Faster", "steered": true }),
            "Steered: Faster",
        ),
        (ended("endTurn"), "Turn ended."),
        (ended("maxTokens"), "Turn ended: token limit."),
        (ended("maxTurnRequests"), "Turn ended: too many turns."),
        (ended("refusal"), "Turn ended: refusal."),
        (ended("cancelled"), "Stopped in Harness."),
        (ended("signIn"), "Turn ended: sign-in error."),
        (ended("failed"), "Turn ended: agent error."),
        (ended("crashed"), "The session has crashed."),
        (ended("later"), "Turn ended: unknown reason."),
    ] {
        assert_eq!(heard(&mut at, what), line);
    }
}

#[test]
fn a_message_shows_its_citations_its_text_and_its_images() {
    let mut at = AtConsole::live(&json!({}));
    let source = Source::Reply { by: None };
    let citation = Citation {
        source,
        quote: "The list jumps.".to_string(),
        comment: "Why?".to_string(),
    };
    let text = compose(&[citation], "Look again.");
    let message = json!({ "kind": "message", "text": text, "images": 2 });
    at.hears(Some(message), &json!({ "inTurn": true }));
    let log = at.log();
    let last = log.last().expect("an entry");
    assert_eq!((last.line.as_str(), last.images), ("Message", 2));
    assert_eq!(last.text, "Look again.");
    assert_eq!(last.citations[0].from, "Reply");
    assert_eq!(last.citations[0].quote, "The list jumps.");
    assert_eq!(last.citations[0].comment, "Why?");
    assert!(last.at > 1_700_000_000_000);
}

#[test]
fn the_log_keeps_its_last_two_hundred_lines() {
    let mut at = AtConsole::live(&json!({}));
    for _ in 0..210 {
        at.hears(Some(json!({ "kind": "stop" })), &json!({}));
    }
    let log = at.log();
    assert_eq!(log.len(), 200);
    let steps = log.windows(2).map(|two| two[1].number - two[0].number);
    assert!(steps.eq(std::iter::repeat_n(1, 199)));
    at.sent();
    at.hears(Some(json!({ "kind": "stop" })), &json!({}));
    let sent = at.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["kind"], "logged");
    assert_eq!(sent[0]["entries"].as_array().map(Vec::len), Some(1));
}
