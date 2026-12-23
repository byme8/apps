use serde_json::json;
use ui_kit_gpui::highlight::Lang;

use super::file_language;
use crate::thread::tool_call::ToolCall;

fn read(status: &str) -> ToolCall {
    let patch = json!({
        "id": "read",
        "title": "Read src/main.rs",
        "kind": "read",
        "status": status,
        "paths": ["src/main.rs"],
        "content": [{ "kind": "text", "value": "fn main() {}" }],
    });
    ToolCall::new(serde_json::from_value(patch).expect("a tool call in the server's shape"))
}

#[test]
fn the_text_of_a_failed_read_stays_plain() {
    // TEST_POINT: D28, a failed read shows an error message, and coloured as Rust it would look like the file
    assert_eq!(file_language(&read("completed")), Some(Lang::Rust));
    assert_eq!(file_language(&read("failed")), None);
}
