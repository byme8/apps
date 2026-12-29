use std::fs;

use serde_json::{Value, json};

use super::{text, turn};
use crate::desk::tests::hand::{App, launch};
use crate::link::around::cited::{Cited, Citing};
use crate::link::intent::Intent;
use crate::server::event::{Event, ToolPatch, Update};
use crate::store::images;
use crate::store::pages::{self, PageFile};
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, SendMode};
use crate::thread::transcript::Content;
use crate::thread::transcript::page::Page;

const FORK: u64 = 2;
const NOTE: &str = "Forked from \u{201C}Thread 1\u{201D}";

fn asks(app: &mut App, entry: u64, question: &str) {
    app.does(Intent::Fork(Citing {
        thread: 1,
        entry,
        what: Cited::Reply {
            text: "noted".to_string(),
        },
        comment: question.to_string(),
    }));
}

fn told() -> App {
    let mut app = launch(1, &[1], |_| {});
    turn(&mut app, "the word is walrus", "noted");
    app
}

fn sent(app: &App) -> Vec<Value> {
    app.told("resume", "sent")
}

#[test]
fn a_question_in_a_fork_goes_to_a_copy_of_the_session_below_the_thread() {
    let mut app = told();
    asks(&mut app, 2, "Why a walrus?");

    assert_eq!(app.room.open(), Some(FORK));
    assert_eq!(app.told("resume", "fork"), [json!(true)]);
    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
    assert_eq!(app.told("resume", "mark"), [json!("noted")]);
    assert_eq!(app.told("prompt", "thread"), [json!(1), json!(FORK)]);
    let question = "**Citation 1**, from a reply of Fake agent:\n\n> noted\n\nWhy a walrus?";
    assert_eq!(app.told("prompt", "text")[1], json!(question));
    let context = app.told("prompt", "context")[1].clone();
    let context = context.as_str().expect("what a fork is");
    assert!(
        context.starts_with("<fork>\nThe conversation was forked here.")
            && !context.contains("walrus")
    );

    let record = app.room.record(FORK).expect("the fork");
    assert_eq!(record.parent, Some(ThreadId(1)));
    assert_eq!(record.title.as_deref(), Some("Why a walrus?"));
    let shown = app.room.said_by(FORK);
    assert_eq!(shown, ["the word is walrus", "noted", NOTE, question]);
    assert_eq!(app.room.said_by(1), ["the word is walrus", "noted"]);
}

#[test]
fn a_fork_of_a_working_thread_has_what_was_said_and_the_thread_works_on() {
    let mut app = told();
    app.starts_turn("go on");
    app.update(1, text(" half"));
    asks(&mut app, 2, "Why?");

    assert_eq!(app.told("interrupt", "thread"), [] as [Value; 0]);
    assert_eq!(sent(&app)[0].as_array().map(Vec::len), Some(2));
    let shown = app.room.said_by(FORK);
    assert_eq!(shown[..3], ["the word is walrus", "noted", "go on"]);
    assert_eq!(app.told("prompt", "thread").len(), 3);
}

#[test]
fn a_fork_that_never_opened_is_still_one_after_a_restart() {
    let mut app = told();
    app.hand.holds_openings = true;
    asks(&mut app, 2, "Why?");
    assert_eq!(app.room.record(FORK).expect("the fork").session, None);

    let mut app = app.restart();
    assert_eq!(app.room.record(FORK).expect("the fork").session, None);
    app.sends("Now?");

    assert_eq!(app.told("resume", "fork"), [json!(true)]);
    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
}

#[test]
fn a_fork_that_opened_but_took_no_message_is_still_one_after_a_restart() {
    // TEST_POINT: the agent writes a forked session only with its first message
    let mut app = told();
    app.hand.holds_prompts = true;
    asks(&mut app, 2, "Why?");
    assert_eq!(app.room.record(FORK).expect("the fork").session, None);

    let mut app = app.restart();
    app.sends("Now?");

    assert_eq!(app.told("resume", "fork"), [json!(true)]);
    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
}

#[test]
fn a_message_that_was_refused_does_not_use_up_the_word_on_the_fork() {
    let mut app = told();
    app.hand.refuses_prompts = true;
    asks(&mut app, 2, "Why?");
    app.hand.refuses_prompts = false;
    app.does(Intent::Retry { thread: FORK });
    app.sends("Once more");
    app.update(FORK, super::ended());
    app.sends("And then?");

    let context = app.told("prompt", "context");
    let has_word = |context: &Value| context.as_str().is_some_and(|c| c.starts_with("<fork>"));
    let words: Vec<bool> = context.iter().map(has_word).collect();
    assert_eq!(words, [false, true, true, false]);
}

#[test]
fn a_fork_has_a_steered_message_only_if_the_agent_took_it() {
    for (is_taken, expected) in [(true, 3), (false, 2)] {
        let mut app = told();
        app.starts_turn("go on");
        app.hand.holds_prompts = !is_taken;
        app.room.talk_mut().thread.set_send_mode(SendMode::Steer);
        app.sends("use the other file");
        assert_eq!(app.told("steer", "thread"), [json!(1)]);
        app.hand.holds_prompts = false;
        asks(&mut app, 2, "Why?");

        assert_eq!(sent(&app)[0].as_array().map(Vec::len), Some(expected));
        let shown = app.room.said_by(FORK);
        let has_steered = shown.iter().any(|said| said == "use the other file");
        assert_eq!(has_steered, is_taken);
    }
}

#[test]
fn an_opened_fork_has_a_session_of_its_own() {
    let mut app = told();
    asks(&mut app, 2, "Why?");
    let session = app.room.record(FORK).expect("the fork").session.clone();
    assert_eq!(session.as_deref(), Some("fork-2"));
    app.update(FORK, super::ended());

    let mut app = app.restart();
    app.sends("And now?");

    assert_eq!(app.told("resume", "session"), [json!("fork-2")]);
    assert_eq!(app.told("resume", "fork"), [Value::Null]);
    assert_eq!(app.told("prompt", "context"), [Value::Null]);
}

#[test]
fn a_fork_without_a_session_to_copy_gets_the_conversation_as_text() {
    let mut app = told();
    app.hand.loses_sessions = true;
    asks(&mut app, 2, "Why?");

    let context = app.told("prompt", "context")[1].clone();
    assert!(context.as_str().expect("a context").contains("walrus"));
}

#[test]
fn a_fork_needs_a_question_and_a_quote_of_the_conversation() {
    let mut app = told();
    asks(&mut app, 2, " \n");
    asks(&mut app, 9, "Why?");
    assert_eq!(app.room.open(), Some(1));
    assert!(app.room.record(FORK).is_none());
}

#[test]
fn pictures_and_pages_of_a_fork_outlive_the_thread_it_came_from() {
    let mut app = told();
    let data = app.room.desk.store.folder().to_path_buf();
    let folder = images::folder_in(&data);
    fs::create_dir_all(&folder).expect("a folder");
    fs::write(folder.join("1-7.png"), "picture").expect("a picture");
    let tool = json!({ "id": "look", "title": "Look", "status": "completed" });
    let mut tool: ToolPatch = serde_json::from_value(tool).expect("a tool");
    tool.kept = Some(vec![ImageFile("1-7.png".to_string())]);
    app.say(Event::Update {
        thread: ThreadId(1),
        update: Update::Tool(tool),
    });
    let talk = app.room.talk_mut();
    let entry = talk.thread.reserve_page();
    let page = Page {
        title: "Chart".to_string(),
        height: 100,
        source: None,
    };
    talk.thread.show_page(entry, page);
    let file = |thread| PageFile {
        thread: ThreadId(thread),
        entry,
    };
    pages::write(&data, file(1), b"<p>").expect("a page");

    asks(&mut app, 2, "Why?");
    pages::delete(&data, file(1)).expect("deleted");
    assert_eq!(fs::read(file(FORK).path(&data)).expect("kept"), b"<p>");

    images::delete(&data, &ImageFile("1-7.png".to_string())).expect("deleted");
    let entries = app.room.talk_of(FORK).thread.transcript().entries();
    let shown = entries.iter().find_map(|entry| match &entry.content {
        Content::Tool(tool) => tool.images.first(),
        _ => None,
    });
    let shown = shown.expect("a picture of its own");
    assert_eq!(shown.0, "2-7.png");
    let picture = fs::read(folder.join(&shown.0));
    assert_eq!(picture.expect("kept"), b"picture");
}
