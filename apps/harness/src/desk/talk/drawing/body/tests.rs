use serde_json::{Value, json};

use super::{Made, body};
use crate::link::body::{Body, Part, Sides};
use crate::link::change::Counts;
use crate::thread::tool_call::ToolCall;

fn tool(patch: Value) -> ToolCall {
    ToolCall::new(serde_json::from_value(patch).expect("a tool call in the server's shape"))
}

fn shown(patch: Value) -> Body {
    body(&tool(patch), false, std::iter::empty())
}

fn read(status: &str, text: &str) -> Part {
    let mut shown = shown(json!({
        "id": "read",
        "kind": "read",
        "status": status,
        "paths": ["src/main.rs"],
        "content": [{ "kind": "text", "value": text }],
    }));
    assert_eq!(shown.paths, ["src/main.rs"]);
    shown.parts.pop().expect("the text")
}

fn text(text: &str, language: Option<&str>, is_cut: bool) -> Part {
    Part::Text {
        text: text.to_string(),
        language: language.map(str::to_string),
        is_cut,
    }
}

#[test]
fn the_text_of_a_failed_read_stays_plain() {
    let code = "fn main() {}";
    assert_eq!(read("completed", code), text(code, Some("rust"), false));
    assert_eq!(read("failed", code), text(code, None, false));
}

#[test]
fn a_text_that_was_cut_says_so() {
    for what in ["characters", "parts"] {
        let cut = format!("fn main()\n\n[Cut here: 12 more {what} are not shown.]");
        assert_eq!(read("completed", &cut), text(&cut, Some("rust"), true));
    }
}

#[test]
fn a_change_that_was_too_large_names_its_file() {
    let said = "The change to /work/a.rs was too large to show.";
    let content = json!([{ "kind": "text", "value": said }]);
    let shown = shown(json!({ "id": "1", "paths": ["/work/a.rs"], "content": content }));
    let too_large = Part::Diff {
        path: "/work/a.rs".to_string(),
        counts: None,
        patch: None,
        sides: None,
        is_too_large: true,
    };
    assert_eq!((shown.paths, shown.parts), (Vec::new(), vec![too_large]));
}

#[test]
fn fields_are_shown_for_a_permission_or_when_there_is_nothing_else() {
    let fields = json!({ "kind": "fields", "value": "depth: 2" });
    let bare = json!({ "id": "1", "input": [fields] });
    assert_eq!(shown(bare).fields.as_deref(), Some("depth: 2"));

    let other = json!([{ "kind": "other", "value": "image" }]);
    let fuller = tool(json!({ "id": "1", "input": [fields], "content": other }));
    let row = body(&fuller, false, std::iter::empty());
    assert_eq!(row.fields, None);
    let what = "image".to_string();
    assert_eq!(row.parts, [Part::Hidden { what }]);
    let asked = body(&fuller, true, std::iter::empty());
    assert_eq!(asked.fields.as_deref(), Some("depth: 2"));

    let command = json!([{ "kind": "command", "value": "ls" }, fields]);
    let command = shown(json!({ "id": "1", "input": command }));
    assert_eq!(
        (command.command.as_deref(), command.fields),
        (Some("ls"), None)
    );
}

fn changed(new: &str, patch: Option<&String>) -> (Vec<String>, Part) {
    let value = json!({ "path": "/work/a.rs", "old": "one", "new": new });
    let tool = tool(json!({
        "id": "1",
        "paths": ["/work/a.rs", "/work/b.rs"],
        "content": [{ "kind": "diff", "value": value }],
    }));
    let counts = Counts {
        added: 1,
        removed: 1,
    };
    let made = Made {
        counts: Some(&counts),
        patch,
    };
    let mut body = body(&tool, false, [made].into_iter());
    (body.paths, body.parts.pop().expect("the change"))
}

#[test]
fn both_texts_come_with_the_patch_unless_they_are_large() {
    let patch = "the patch".to_string();
    let sides = |part: Part| match part {
        Part::Diff { sides, patch, .. } => (sides, patch.is_some()),
        _ => panic!("a change"),
    };
    let (paths, waits) = changed("two", None);
    assert_eq!(paths, ["/work/b.rs"]);
    assert_eq!(sides(waits), (None, false));
    let both = Sides {
        old: Some("one".to_string()),
        new: "two".to_string(),
    };
    assert_eq!(sides(changed("two", Some(&patch)).1), (Some(both), true));
    let large = "x".repeat(1024 * 1024);
    assert_eq!(sides(changed(&large, Some(&patch)).1), (None, true));
}
