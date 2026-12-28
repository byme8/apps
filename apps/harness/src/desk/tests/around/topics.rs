use serde_json::{Value, json};

use super::{SECOND, pick, turn, two_agents};
use crate::desk::tests::hand::App;
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::server::small::SmallFailure;
use crate::thread::ThreadId;

fn finding() -> App {
    let mut app = two_agents();
    turn(&mut app, "a question", &"long ".repeat(14_000));
    pick(&mut app, SECOND, Some("wide"));
    app.sends("next");
    assert_eq!(app.told("askSmall", "harness"), [json!(SECOND)]);
    assert_eq!(app.told("prompt", "thread"), [json!(1)]);
    app
}

fn found(app: &mut App, outcome: Result<Value, SmallFailure>) {
    let mut heard = app.hand.heard.iter();
    let request = heard.find_map(|command| match command {
        Command::AskSmall { request, .. } => Some(*request),
        _ => None,
    });
    let request = request.expect("a request");
    app.say(Event::SmallAnswered {
        thread: ThreadId(1),
        request,
        outcome,
    });
}

fn note(app: &App) -> String {
    let said = app.room.said_by(1).into_iter();
    let mut notes = said.filter(|text| text.starts_with("Sent "));
    notes.next().expect("a note")
}

#[test]
fn stop_while_the_topics_are_found_gives_the_message_back() {
    let mut app = finding();

    app.does(Intent::Stop { thread: 1 });

    assert_eq!(app.told("stopSmall", "thread"), [json!(1)]);
    assert_eq!(app.room.talk().unsent().text, "next");
    assert_eq!(app.told("prompt", "thread"), [json!(1)]);
}

#[test]
fn the_message_goes_with_the_topics_once_they_are_found() {
    let mut app = finding();
    let topic = json!({
        "number": 1, "title": "One matter", "mention": "It ended well.",
        "isFinished": true, "buildsOn": [], "text": "all of it",
    });
    let answer = json!({ "segments": [{ "from": 1, "topic": 1 }], "topics": [topic] });

    found(&mut app, Ok(answer));

    assert_eq!(app.mark(1), Mark::Working);
    let contexts = app.told("prompt", "context");
    let context = contexts[1].as_str().expect("a context");
    assert!(context.contains("a question") && context.contains("One matter"));
    assert!(note(&app).contains("compacted"), "{}", note(&app));
}

#[test]
fn the_message_goes_all_the_same_when_the_topics_cannot_be_found() {
    let mut app = finding();

    found(&mut app, Err(SmallFailure::TimeOut));

    assert_eq!(app.told("prompt", "thread").len(), 2);
    let why = "The topics were not found: the small model took too long.";
    assert!(note(&app).ends_with(why), "{}", note(&app));
}
