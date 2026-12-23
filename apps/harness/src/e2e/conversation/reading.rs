use gpui::TestAppContext;
use serde_json::json;

use super::{contents, queued, said};
use crate::e2e::app::{SECONDARY, launch};
use crate::e2e::fixture::{Folder, ended, read_tool, saved, text};
use crate::thread::tool_call::Progress;
use crate::thread::transcript::Content;

const SECOND: &str = "thread \"Thread 2, Fake agent\"";

#[gpui::test]
fn after_a_restart_a_click_shows_the_conversation_and_the_first_key_starts_one_agent(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R1 and R2, reading costs no agent process, and typing starts exactly one
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, text("Done."));
    app.update(1, ended("endTurn"));
    app.click(SECOND);

    let mut app = app.restart(cx, &folder);
    app.click("thread \"Thread 1, Fake agent, Finished\"");

    assert_eq!(said(&mut app, 1), ["go", "Done."]);
    assert!(app.told("create", "thread").is_empty());
    assert!(app.told("resume", "thread").is_empty());
    app.click("text field \"Message\" = \"\"");
    assert!(app.told("resume", "thread").is_empty());
    app.type_text("n");
    assert_eq!(app.told("resume", "thread"), [json!(1)]);
    app.type_text("ext");
    assert_eq!(app.told("resume", "thread"), [json!(1)]);
    assert!(app.told("create", "thread").is_empty());
}

#[gpui::test]
fn a_new_thread_starts_its_agent_at_the_first_key(cx: &mut TestAppContext) {
    // TEST_POINT: R2, a thread that is only opened costs no agent process
    let folder = Folder::new(&saved(2, &[1]));
    let mut app = launch(cx, &folder);

    app.press(&format!("{SECONDARY}-n"));
    app.press("enter");

    assert_eq!(app.message(), "");
    assert!(app.told("create", "thread").is_empty());
    app.type_text("h");
    assert_eq!(app.told("create", "thread"), [json!(3)]);
    app.type_text("ello");
    assert_eq!(app.told("create", "thread"), [json!(3)]);
    assert!(app.told("resume", "thread").is_empty());
}

#[gpui::test]
fn a_tool_that_ran_at_the_end_is_cancelled_and_a_read_steered_message_is_not_offered_again(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R4, nothing may look as if it still ran, and nothing the agent read is sent twice
    let mut start = saved(1, &[1]);
    let mode = serde_json::from_value(json!("steer")).expect("a send mode");
    start.send_mode.insert("fake".to_string(), mode);
    let folder = Folder::new(&start);
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, read_tool("tool-1", "a.rs", "inProgress", ""));
    app.type_text("and this");
    app.press("enter");
    let read = app.told("steer", "uuid");
    let read = read[0].as_str().expect("the id of the message").to_string();

    let mut app = app.restart(cx, &folder);

    let tools: Vec<Progress> = contents(&mut app, 1)
        .into_iter()
        .filter_map(|content| match content {
            Content::Tool(tool) => Some(tool.progress()),
            Content::Text(_) | Content::Plan(_) => None,
        })
        .collect();
    assert_eq!(tools, [Progress::Cancelled]);
    app.hand.read = vec![read];
    app.wake();
    assert_eq!(app.told("resume", "thread"), [json!(1)]);
    assert!(queued(&mut app, 1).is_empty());
    assert_eq!(app.message(), "");
    let steered = said(&mut app, 1);
    assert_eq!(steered.iter().filter(|text| *text == "and this").count(), 1);
}
