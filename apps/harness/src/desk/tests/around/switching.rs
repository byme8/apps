use serde_json::json;

use super::{SECOND, names, options, pick, say_two_agents, text, turn, two_agents, until};
use crate::desk::around::switching::Switch;
use crate::desk::tests::fixture::{FIRST, harness};
use crate::desk::tests::hand::App;
use crate::desk::tests::support::ended;
use crate::desk::tests::{LONGEST_WAIT, Room};
use crate::link::compose::message_box::BoxAct;
use crate::link::compose::options::Worth;
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::event::{Event, OptionValue};
use crate::store::conversation::{Open, read};
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, Message};

const BLOCKED: &str = "Can be picked when Fake agent has finished.";
const THREAD: ThreadId = ThreadId(1);

fn sets(app: &mut App, option: &str, value: &str) {
    let act = BoxAct::SetOption {
        option: option.to_string(),
        worth: Worth::Choice {
            value: value.to_string(),
        },
    };
    app.does(Intent::Compose { thread: 1, act });
}

fn choice(value: &str) -> Option<OptionValue> {
    Some(OptionValue::Choice(value.to_string()))
}

#[test]
fn another_agent_gets_the_conversation_and_the_first_only_what_it_missed() {
    let mut app = two_agents();
    turn(&mut app, "first question", "first reply");
    let shown = options(&app);
    assert_eq!((&*shown.agent, &*shown.model), (FIRST, "Large"));
    assert_eq!(names(&shown.others[0].models), ["Wide", "Narrow"]);

    pick(&mut app, SECOND, Some("wide"));
    let shown = options(&app);
    assert_eq!((&*shown.agent, &*shown.model), (SECOND, "Wide"));
    assert!(shown.shows_own);
    assert_eq!(names(&shown.others[0].models), ["Large", "Small", "Tiny"]);
    turn(&mut app, "second question", "second reply");

    assert_eq!(app.told("create", "harness"), [json!(FIRST), json!(SECOND)]);
    let contexts = app.told("prompt", "context");
    assert!(contexts[1].as_str().expect("all").contains("first reply"));

    pick(&mut app, FIRST, Some("large"));
    app.starts_turn("third question");

    assert_eq!(app.told("resume", "session"), [json!("session-1")]);
    let contexts = app.told("prompt", "context");
    let back = contexts[2].as_str().expect("what was missed");
    assert!(back.contains("second question") && back.contains("second reply"));
    assert!(!back.contains("first"), "{back}");
}

#[test]
fn while_a_turn_runs_another_agent_cannot_be_picked() {
    let mut app = two_agents();
    assert_eq!(options(&app).blocked, None);
    app.starts_turn("go");
    assert_eq!(options(&app).blocked.as_deref(), Some(BLOCKED));

    pick(&mut app, SECOND, Some("wide"));

    assert_eq!(app.told("create", "harness"), [json!(FIRST)]);
    assert!(app.told("close", "thread").is_empty());
    app.update(1, ended());
    let shown = options(&app);
    assert_eq!((&*shown.agent, shown.blocked), (FIRST, None));
}

#[test]
fn switching_and_picking_an_effort_starts_nothing_and_stores_no_session() {
    let mut app = two_agents();

    pick(&mut app, SECOND, Some("wide"));
    sets(&mut app, "effort", "deep");

    assert!(app.told("create", "thread").is_empty());
    assert!(app.told("resume", "thread").is_empty());
    assert_eq!(app.room.record(1).expect("a thread").harness, SECOND);
    let Room { desk, scratch, .. } = app.room;
    drop(desk);
    let database = Open::at(&scratch.file("data")).expect("the database");
    let view = database.view().expect("a view");
    assert!(read(&view, 1).expect("a conversation").sessions.is_empty());
}

#[test]
fn the_options_of_each_agent_are_kept_over_a_restart() {
    let mut app = two_agents();
    app.starts_turn("go");
    app.update(1, text("done"));
    app.update(1, ended());
    sets(&mut app, "effort", "high");
    pick(&mut app, SECOND, Some("wide"));
    sets(&mut app, "effort", "deep");

    let mut app = app.restart();
    say_two_agents(&mut app);
    until(&mut app, |options| options.model == "Wide");

    assert_eq!(options(&app).effort.as_deref(), Some("Deep"));
    let picks = app.room.record(1).expect("a thread").picks.clone();
    assert_eq!(picks[SECOND].get("effort").cloned(), choice("deep"));
    assert_eq!(picks[SECOND].get("model").cloned(), choice("wide"));
    assert_eq!(picks[FIRST].get("effort").cloned(), choice("high"));
}

#[test]
fn an_agent_picked_without_a_model_starts_in_its_default_mode() {
    let mut app = two_agents();
    let modes = [(SECOND.to_string(), "plan".to_string())];
    let store = &mut app.room.desk.store;
    store.change(|saved| saved.default_modes = modes.into());
    let edit = |started| move |record: &mut Record| record.started = started;
    store.edit(THREAD, edit(false));

    pick(&mut app, SECOND, None);

    let picked = app.room.record(1).expect("a thread").picked();
    assert_eq!(picked.get("mode").cloned(), choice("plan"));
    assert_eq!(picked.get("model"), None);
}

#[test]
fn what_waits_is_held_after_a_switch() {
    let mut app = two_agents();
    app.starts_turn("go");
    app.update(1, ended());
    let queue = app.room.talk_mut().thread.queue_mut();
    queue.put_first(Message::plain("later"));
    queue.hold();

    pick(&mut app, SECOND, Some("wide"));

    assert_eq!(app.told("prompt", "thread").len(), 1);
    assert_eq!(app.room.queued(), ["later"]);
    assert_eq!(app.mark(1), Mark::Held);
}

#[test]
fn the_title_of_an_agent_that_got_earlier_entries_is_ignored() {
    let mut app = two_agents();
    let title = |title| json!({ "event": "title", "data": { "title": title } });
    turn(&mut app, "first question", "first reply");
    app.update(1, title("About the first"));
    pick(&mut app, SECOND, Some("wide"));
    app.starts_turn("second question");

    app.update(1, title("About the second"));

    let title = app.room.record(1).expect("a thread").title.clone();
    assert_eq!(title.as_deref(), Some("About the first"));
}

#[test]
fn whether_pictures_are_refused_goes_with_the_agent() {
    let mut app = two_agents();
    let mut second = harness(SECOND, "Second agent");
    second.images = false;
    let first = harness(FIRST, "Fake agent");
    app.say(Event::Harnesses(vec![first, second]));
    let picture = Message {
        images: vec![ImageFile("1-1.png".to_string())],
        ..Message::plain("look")
    };
    let queue = app.room.talk_mut().thread.queue_mut();
    queue.put_first(picture);
    queue.hold();
    assert_eq!(app.room.talk().refusal_of_queue(), None);

    pick(&mut app, SECOND, Some("wide"));
    let refusal = app.room.talk().refusal_of_queue().expect("a refusal");
    assert!(refusal.starts_with("Second agent does not take images."));

    pick(&mut app, FIRST, Some("large"));
    assert_eq!(app.room.talk().refusal_of_queue(), None);
}

#[test]
fn a_switch_while_the_copy_is_read_keeps_the_models_apart() {
    let mut app = two_agents();
    turn(&mut app, "first question", "first reply");
    let desk = &mut app.room.desk;
    desk.save_now(THREAD);
    desk.forget(THREAD);
    desk.open_talk(THREAD);

    desk.hand_over(&Switch::new(THREAD, SECOND, Some("narrow".to_string())));
    while app.room.talk_of(1).has_to_deliver() {
        let note = app.room.notes.recv_timeout(LONGEST_WAIT);
        app.room.desk.take(note.expect("the stored conversation"));
    }

    let shown = options(&app);
    assert_eq!(shown.agent, SECOND);
    let own: Vec<_> = shown.own.iter().flat_map(|o| names(&o.groups)).collect();
    assert!(!own.contains(&"Large"), "{own:?}");
    until(&mut app, |options| options.model == "Narrow");
    assert_eq!(app.room.said_by(1), ["first question", "first reply"]);
}
