use gpui::TestAppContext;
use serde_json::json;

use crate::e2e::app::{App, launch};
use crate::e2e::fixture::{Folder, saved};
use crate::server::event::{Event, Failure, OptionValue};

const DEFAULT: &str = "select \"Default\"";
const SEARCH: &str = "Search models";

fn offered(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    app.wake();
    let commands = json!([{ "name": "review", "description": "", "hint": null }]);
    app.update(1, json!({ "event": "commands", "data": commands }));
    app
}

#[gpui::test]
fn an_offer_shows_without_an_agent_and_a_pick_is_set_when_it_starts(cx: &mut TestAppContext) {
    // TEST_POINT: R2 and R9, a model is picked before the agent runs, and it is the one that answers
    let folder = Folder::new(&saved(1, &[1]));
    let app = offered(cx, &folder);
    let mut app = app.restart(cx, &folder);

    assert!(app.shows(DEFAULT), "{}", app.shown());
    app.click(DEFAULT);
    app.click("model \"Small\"");
    app.press("escape");

    assert!(app.shows("select \"Small\""), "{}", app.shown());
    assert!(app.told("create", "thread").is_empty());
    assert!(app.told("setOption", "value").is_empty());
    let picked = folder.saved().threads[0].options.get("model").cloned();
    assert_eq!(picked, Some(OptionValue::Choice("small".to_string())));

    app.hand.holds_openings = true;
    app.type_text("/rev");
    assert!(
        app.shows("picker row \"/review\" selected"),
        "{}",
        app.shown()
    );
    app.hand.open_held();
    app.settle();
    assert_eq!(app.told("setOption", "value"), [json!("small")]);
}

#[gpui::test]
fn the_model_picker_stays_open_when_the_agent_disconnects(cx: &mut TestAppContext) {
    // TEST_POINT: R9, losing the agent must not close what the user is choosing from
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = offered(cx, &folder);
    app.click("select \"Large\"");
    assert!(app.field(SEARCH).is_some());

    app.hand.say(Event::Closed {
        reason: Failure {
            message: "The agent server has stopped.".to_string(),
            stderr: String::new(),
        },
    });
    app.settle();

    assert!(app.field(SEARCH).is_some(), "{}", app.shown());
    assert!(app.shows("model \"Small\""));
}
