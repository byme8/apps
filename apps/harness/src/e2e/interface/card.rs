use gpui::TestAppContext;
use serde_json::json;

use crate::e2e::app::launch;
use crate::e2e::fixture::{Folder, saved};
use crate::server::event::Usage;
use crate::thread::transcript::Content;
use crate::ui::shell::Shell;

const NOWHERE: &str = "/harness-test-no-such-folder";
const MISSING: &str =
    "Could not start the terminal: the folder /harness-test-no-such-folder is missing";
const TOGGLE: &str = "icon button \"U+EAE8\"";

fn failure(app: &mut crate::e2e::app::App) -> Option<String> {
    app.shell(|shell| shell.terminal_failure().map(str::to_string))
}

#[gpui::test]
fn the_terminal_button_and_key_ask_for_a_shell_in_the_threads_folder(cx: &mut TestAppContext) {
    // TEST_POINT: both ways lead to the terminal, and a missing folder is told instead of a shell
    let mut start = saved(1, &[1]);
    start.threads[0].folder = NOWHERE.into();
    let folder = Folder::new(&start);

    let mut app = launch(cx, &folder);
    app.click(TOGGLE);
    assert_eq!(
        failure(&mut app).as_deref(),
        Some(MISSING),
        "{}",
        app.shown()
    );
    drop(app);

    let mut app = launch(cx, &folder);
    app.press("ctrl-`");
    assert_eq!(failure(&mut app).as_deref(), Some(MISSING));
}

#[gpui::test]
fn the_details_card_has_the_context_the_agent_reports(cx: &mut TestAppContext) {
    // TEST_POINT: the user sees how full the context is
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");

    app.update(
        1,
        json!({ "event": "usage", "data": { "used": 24_000, "size": 200_000 } }),
    );

    assert!(
        app.shows("pressable \"Open the folder\""),
        "{}",
        app.shown()
    );
    let shown = app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        shell.read(cx).details_usage(cx)
    });
    let usage = Usage {
        used: 24_000,
        size: 200_000,
    };
    assert_eq!(shown, Some(usage));
}

#[gpui::test]
fn an_ended_sub_agent_can_be_opened_after_the_next_message_and_a_restart(cx: &mut TestAppContext) {
    // TEST_POINT: the user can look at what an ended sub-agent did for as long as the thread is there
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    let agent = |state: &str| {
        json!({ "event": "subAgents", "data": { "list": [{
            "id": "sub-1", "name": "Find it", "state": state, "started": 1_000, "ended": 43_000,
            "context": 16_902
        }] } })
    };
    let step = |step: serde_json::Value| json!({ "event": "subAgentStep", "data": { "id": "sub-1", "step": step } });
    let row = "sub-agent \"Find it, done, 42 seconds, Context: 16,902 tokens\"";
    let read = "Read the exporter";
    app.starts_turn("go");
    app.update(1, agent("working"));
    app.update(
        1,
        step(json!({ "event": "asked", "data": { "text": "Look for it" } })),
    );
    app.update(
        1,
        step(json!({ "event": "tool", "data": {
            "id": "tool-1", "title": read, "kind": "read", "status": "completed"
        } })),
    );
    app.update(1, agent("done"));

    app.update(1, json!({ "event": "subAgents", "data": { "list": [] } }));
    assert!(app.shows(row), "{}", app.shown());

    let mut app = app.restart(cx, &folder);
    assert!(app.shows(row), "{}", app.shown());
    app.click("pressable \"Open the sub-agent \u{201C}Find it\u{201D}\"");
    let entries = app.shell(|shell| shell.active_pane().cloned());
    let entries = app.cx.update(|_, cx| {
        let pane = entries.expect("the thread").read(cx);
        let run = pane.thread().opened_sub_agent().expect("the sub-agent");
        let entries = run.entries().iter();
        let told = entries.map(|entry| match &entry.content {
            Content::Text(text) => text.text.clone(),
            Content::Tool(tool) => format!("{} {:?}", tool.title, tool.progress()),
            Content::Plan(_) => String::new(),
        });
        told.collect::<Vec<_>>()
    });
    assert_eq!(entries, ["Look for it", "Read the exporter Done"]);
}
