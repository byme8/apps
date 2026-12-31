use serde_json::json;

use super::support::{heard, working};
use crate::thread::Thread;
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::Content;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;
const NOW: u64 = 100 * DAY_MS;

fn asked(status: &str) -> ToolCall {
    let mut thread = working("go");
    let run = json!({ "name": "Build", "script": "await sh('true')" });
    let tool = json!({ "id": "t1", "title": "Build", "status": status, "run": run });
    heard(&mut thread, json!({ "event": "tool", "data": tool }));
    call(&thread)
}

fn call(thread: &Thread) -> ToolCall {
    let mut entries = thread.transcript().entries().iter();
    let found = entries.find_map(|entry| match &entry.content {
        Content::Tool(tool) => Some(tool.clone()),
        _ => None,
    });
    found.expect("the call")
}

fn has_script(call: &ToolCall) -> bool {
    call.run.as_ref().is_some_and(|run| run.script.is_some())
}

#[test]
fn the_script_of_a_refused_run_goes_two_weeks_after_it_was_first_seen() {
    let mut call = asked("rejected");

    assert!(call.forget_old_script(NOW));
    assert!(!call.forget_old_script(NOW + 14 * DAY_MS));
    assert!(has_script(&call));

    assert!(call.forget_old_script(NOW + 14 * DAY_MS + 1));
    assert!(!has_script(&call));
}

#[test]
fn the_script_of_a_run_that_still_asks_stays() {
    let mut call = asked("pending");

    assert!(!call.forget_old_script(NOW));
    assert!(!call.forget_old_script(NOW + 30 * DAY_MS));
    assert!(has_script(&call));
}
