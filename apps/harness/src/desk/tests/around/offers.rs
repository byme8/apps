use serde_json::json;

use super::{SECOND, names, offered, options, say_two_agents, until};
use crate::desk::tests::fixture::{self, FIRST};
use crate::desk::tests::hand::{App, launch};
use crate::harness::Harness;
use crate::server::command::Command;
use crate::server::event::Event;

fn asked(app: &App) -> Vec<String> {
    let commands = app.room.commands.try_iter();
    let asked = commands.filter_map(|command| match command {
        Command::Offer { harness } => Some(harness),
        _ => None,
    });
    asked.collect()
}

fn models(app: &App) -> Vec<String> {
    let others = options(app).others;
    let models = others.iter().flat_map(|other| names(&other.models));
    models.map(str::to_string).collect()
}

fn missing() -> Harness {
    let mut missing = fixture::harness("third", "Third agent");
    missing.state = serde_json::from_value(json!({ "kind": "missing" })).expect("a state");
    missing
}

#[test]
fn each_ready_agent_is_asked_for_its_models_when_the_agents_are_known() {
    let app = launch(1, &[1], |_| {});
    asked(&app);
    let mut app = app;
    let all = vec![
        fixture::harness(FIRST, "Fake agent"),
        fixture::harness(SECOND, "Second agent"),
        missing(),
    ];
    app.room.desk.route(Event::Harnesses(all));
    assert_eq!(asked(&app), [FIRST, SECOND]);
}

#[test]
fn models_told_without_a_thread_are_shown_and_an_empty_answer_changes_nothing() {
    let mut app = launch(1, &[1], |_| {});
    say_two_agents(&mut app);
    let told = |options| Event::Offer {
        harness: SECOND.to_string(),
        options,
    };
    app.say(told(offered()));
    until(&mut app, |options| {
        options.others.iter().any(|other| !other.models.is_empty())
    });
    assert_eq!(models(&app), ["Wide", "Narrow"]);
    app.say(told(Vec::new()));
    let conversations = app.room.desk.store.conversations();
    let folder = &app.room.record(1).expect("a thread").folder;
    let kept = conversations.read_offer(SECOND, folder).recv();
    let kept = kept.expect("an answer").expect("an offer");
    assert_eq!(kept.options.len(), offered().len());
}
