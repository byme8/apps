use serde_json::{Value, json};

use super::{question_about, title_of};
use crate::thread::tool_call::ToolCall;

fn tool(patch: Value) -> ToolCall {
    ToolCall::new(serde_json::from_value(patch).expect("a tool call in the server's shape"))
}

#[test]
fn each_kind_of_work_has_a_question_of_its_own() {
    let questions = [
        ("read", "Allow reading this?"),
        ("edit", "Allow this change?"),
        ("delete", "Allow deleting this?"),
        ("move", "Allow moving this?"),
        ("search", "Allow this search?"),
        ("lookUp", "Allow this search?"),
        ("execute", "Allow running this command?"),
        ("fetch", "Allow fetching this?"),
        ("switchMode", "Allow switching to another mode?"),
        ("think", "Allow this?"),
        ("question", "Allow this?"),
        ("thread", "Allow this?"),
        ("other", "Allow this?"),
    ];
    for (kind, question) in questions {
        let tool = tool(json!({ "id": "1", "kind": kind }));
        assert_eq!(question_about(&tool), question, "{kind}");
    }
}

#[test]
fn a_change_to_a_file_that_is_not_there_creates_it() {
    let new = json!({ "kind": "diff", "value": { "path": "/a", "new": "one" } });
    let old = json!({ "kind": "diff", "value": { "path": "/b", "old": "", "new": "one" } });
    let edit = |content: Value| tool(json!({ "id": "1", "kind": "edit", "content": content }));
    let creates = "Allow creating this file?";
    assert_eq!(question_about(&edit(json!([new]))), creates);
    assert_eq!(
        question_about(&edit(json!([new, old]))),
        "Allow this change?"
    );
}

#[test]
fn a_title_that_only_repeats_the_command_is_left_out() {
    let input = json!([{ "kind": "command", "value": "ls" }]);
    let titled =
        |title: &str| title_of(&tool(json!({ "id": "1", "title": title, "input": input })));
    assert_eq!(titled("ls"), "");
    assert_eq!(titled("  "), "");
    assert_eq!(titled("List the files"), "List the files");
}
