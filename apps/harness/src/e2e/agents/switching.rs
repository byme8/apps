use gpui::TestAppContext;
use serde_json::json;

use super::{pane, prepared, say_two_agents, turn, two_agents};
use crate::e2e::app::{App, SECONDARY};
use crate::e2e::fixture::{ended, text};
use crate::server::event::OptionValue;
use crate::store::conversation::{Open, read};

const LARGE: &str = "select \"Large\"";
const SEARCH: &str = "Search models";
const BLOCKED: &str = "Can be picked when Fake agent has finished.";

fn pick(app: &mut App, control: &str, model: &str) {
    app.click(control);
    app.click(model);
    app.press("escape");
}

#[gpui::test]
fn another_agent_gets_the_conversation_and_the_first_only_what_it_missed(cx: &mut TestAppContext) {
    // TEST_POINT: R9 and R10, one thread goes on with another agent and comes back
    let folder = prepared();
    let mut app = two_agents(cx, &folder);
    turn(&mut app, "first question", "first reply");

    app.click(LARGE);
    assert!(app.shows("model \"Large\" checked"), "{}", app.shown());
    assert!(app.shows("model \"Wide\""), "{}", app.shown());
    app.type_text("wid");
    assert!(app.shows("model \"Wide\" selected"), "{}", app.shown());
    assert!(!app.shows("model \"Small\""));
    app.press("enter");
    app.press("escape");
    turn(&mut app, "second question", "second reply");

    assert_eq!(
        app.told("create", "harness"),
        [json!("fake"), json!("second")]
    );
    let contexts = app.told("prompt", "context");
    assert!(contexts[1].as_str().expect("all").contains("first reply"));

    pick(&mut app, LARGE, "model \"Large\"");
    app.starts_turn("third question");

    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
    let contexts = app.told("prompt", "context");
    let back = contexts[2].as_str().expect("what was missed");
    assert!(back.contains("second question") && back.contains("second reply"));
    assert!(!back.contains("first"), "{back}");
}

#[gpui::test]
fn while_a_turn_runs_another_agent_cannot_be_picked(cx: &mut TestAppContext) {
    // TEST_POINT: R9, a running turn must not be left without its thread
    let folder = prepared();
    let mut app = two_agents(cx, &folder);
    app.starts_turn("go");

    app.click(LARGE);
    let reason = pane(&mut app, |pane, _| pane.blocked_reason());
    assert_eq!(reason.as_deref(), Some(BLOCKED));
    assert!(app.shows("model \"Wide\" disabled"), "{}", app.shown());
    app.press(&format!("{SECONDARY}-4"));
    app.type_text("wide");
    assert_eq!(app.field(SEARCH).as_deref(), Some("wide"));
    app.press("enter");
    app.click("model \"Wide\" disabled");
    app.press("escape");

    assert_eq!(app.told("create", "harness"), [json!("fake")]);
    assert!(app.told("close", "thread").is_empty());
    app.update(1, ended("endTurn"));
    assert!(app.shows(LARGE));
}

#[gpui::test]
fn switching_and_picking_an_effort_starts_nothing_and_stores_no_session(cx: &mut TestAppContext) {
    // TEST_POINT: stage 04, looking at another agent costs no process and no session
    let folder = prepared();
    let mut app = two_agents(cx, &folder);

    pick(&mut app, "select \"Default\"", "model \"Wide\"");
    pick(&mut app, "select \"Wide\"", "effort \"Deep\"");

    assert!(app.told("create", "thread").is_empty());
    assert!(app.told("resume", "thread").is_empty());
    drop(app);
    assert_eq!(folder.saved().threads[0].harness, "second");
    let database = Open::at(&folder.data()).expect("the database");
    let view = database.view().expect("a view");
    assert!(read(&view, 1).expect("a conversation").sessions.is_empty());
}

#[gpui::test]
fn the_options_of_each_agent_are_kept_over_a_restart(cx: &mut TestAppContext) {
    // TEST_POINT: R9, each agent is as it was left, and never has the value of another
    let folder = prepared();
    let mut app = two_agents(cx, &folder);
    app.starts_turn("go");
    app.update(1, text("done"));
    app.update(1, ended("endTurn"));
    app.click(LARGE);
    app.click("effort \"High\"");
    app.press("escape");
    pick(&mut app, LARGE, "model \"Wide\"");
    pick(&mut app, "select \"Wide\"", "effort \"Deep\"");

    let mut app = app.restart(cx, &folder);
    say_two_agents(&mut app);

    assert!(app.shows("select \"Wide\""), "{}", app.shown());
    drop(app);
    let picks = folder.saved().threads[0].picks.clone();
    let choice = |value: &str| Some(OptionValue::Choice(value.to_string()));
    assert_eq!(picks["second"].get("effort").cloned(), choice("deep"));
    assert_eq!(picks["second"].get("model").cloned(), choice("wide"));
    assert_eq!(picks["fake"].get("effort").cloned(), choice("high"));
}

#[gpui::test]
fn stop_while_the_topics_are_found_gives_the_message_back(cx: &mut TestAppContext) {
    // TEST_POINT: R12 and R19, a compaction of minutes must be stoppable
    let folder = prepared();
    let mut app = two_agents(cx, &folder);
    turn(&mut app, "a question", &"long ".repeat(14_000));
    pick(&mut app, LARGE, "model \"Wide\"");

    app.type_text("next");
    app.press("enter");
    assert_eq!(app.told("askSmall", "harness"), [json!("second")]);
    app.click("button \"Stop\"");

    assert_eq!(app.told("stopSmall", "thread"), [json!(1)]);
    assert_eq!(app.message(), "next");
    assert_eq!(app.told("prompt", "thread"), [json!(1)]);
}
