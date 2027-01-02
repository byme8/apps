use serde_json::json;

use super::{Led, led, text_of, under};
use crate::desk::around::switching::Switch;
use crate::desk::tests::board::{BoardLabel, WORKING, needs_you};
use crate::desk::tests::fixture::options;
use crate::server::event::{Event, OptionValue};
use crate::store::record::{GroupId, GroupRecord};
use crate::thread::ThreadId;
use crate::thread::options::MODE;

fn with_group() -> Led {
    led(1, |saved| {
        saved.groups.push(GroupRecord {
            id: GroupId(7),
            name: "Exports".to_string(),
            collapsed: false,
            notes: String::new(),
            revision: 0,
            notes_by: None,
        });
    })
}

#[test]
fn a_new_task_works_on_the_board_with_the_frame_of_its_wish() {
    // TEST_POINT: R4 and R5
    let mut led = led(1, |_| {});
    let looked = led.gives_new(json!({ "title": "Exporter" }));
    let done = led.gives_new(json!({ "title": "Notes", "how": "do" }));

    assert_eq!(led.app.room.card_place(looked), WORKING);
    let record = led.record(looked);
    assert_eq!(record.title.as_deref(), Some("Exporter"));
    assert!(record.task.is_some() && record.parent.is_none());
    let sent = led.last_sent_to(looked).text;
    assert!(sent.starts_with("<apparatus_task>") && sent.contains("Look into it."));
    assert!(sent.contains("Change no file before the user has agreed"));
    let sent = led.last_sent_to(done).text;
    assert!(sent.contains("Do the work that is asked for."));
    assert!(!sent.contains("Change no file"));
}

#[test]
fn a_thread_that_gets_a_task_keeps_its_place_and_has_its_own_card() {
    // TEST_POINT: R34, also with "Check", where another thread below would be folded
    let mut led = led(2, |saved| under(saved, 1, 2));
    assert!(led.app.room.cards().iter().all(|card| card.thread != 2));

    led.gives_to(2);
    assert_eq!(led.record(2).parent, Some(ThreadId(1)));
    assert_eq!(led.app.room.card_place(2), WORKING);
    assert!(led.last_sent_to(2).text.contains("<apparatus_task>"));

    led.reports(2, "check", "It is fast now");
    led.ends(2);
    assert_eq!(led.app.room.card_place(2), needs_you(BoardLabel::Check));
    assert!(led.app.room.card(1).below.is_empty());
}

#[test]
fn a_settled_thread_that_gets_a_task_comes_back() {
    let mut led = led(1, |saved| saved.threads[0].aside = true);
    led.gives_to(1);
    assert!(!led.record(1).aside);
    assert_eq!(led.app.room.card_place(1), WORKING);
}

#[test]
fn a_task_goes_into_a_group_that_is_there_and_into_no_other() {
    // TEST_POINT: R4 for groups
    let mut led = with_group();
    let given = led.gives_new(json!({ "group": "Exports" }));
    assert_eq!(led.record(given).group, Some(GroupId(7)));

    let folder = led.project();
    let refused = led.gives(json!({ "folder": folder, "group": "Nowhere" }));
    assert_eq!(refused["failed"], json!(true), "{refused}");
    assert!(text_of(&refused).contains("“Exports”"), "{refused}");
    assert_eq!(led.app.room.desk.store.saved().groups.len(), 1);
}

#[test]
fn the_main_thread_goes_only_to_an_agent_with_the_tools() {
    // TEST_POINT: R2
    let mut led = led(1, |_| {});
    led.answers(led.main, "Given.");
    let main = ThreadId(led.main);
    let desk = &mut led.app.room.desk;
    let record = desk.store.thread(main).expect("the main thread");
    let others: Vec<String> = desk
        .outfit_of(record)
        .others
        .iter()
        .map(|other| other.id.clone())
        .collect();
    assert_eq!(others, ["able"]);

    desk.hand_over(&Switch::new(main, "plain", None));
    assert_eq!(led.record(led.main).harness, "fake");
    led.app
        .room
        .desk
        .hand_over(&Switch::new(main, "able", None));
    assert_eq!(led.record(led.main).harness, "able");
}

fn knows_modes(led: &mut Led) {
    let modes = json!([
        { "value": "plan", "name": "Plan", "level": "plan" },
        { "value": "free", "name": "Free", "level": "free" },
        { "value": "edits", "name": "Edits", "level": "edits" },
        { "value": "ask", "name": "Ask", "level": "asks" },
    ]);
    let agents = ["fake", "able"].map(|id| {
        json!({
            "id": id, "name": id, "colour": "#4f39f6",
            "installCommand": "", "signInCommand": "",
            "minVersion": "1.0.0", "steering": true, "images": true,
            "harnessTools": true, "modes": modes,
            "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
        })
    });
    let agents = serde_json::from_value(json!(agents)).expect("agents");
    led.app.say(Event::Harnesses(agents));
    let values =
        ["plan", "free", "edits", "ask"].map(|mode| json!({ "value": mode, "name": mode }));
    let mode =
        json!({ "id": MODE, "name": "Mode", "value": "plan", "groups": [{ "values": values }] });
    let mut options = options();
    options.push(serde_json::from_value(mode).expect("an option"));
    let harness = "able".to_string();
    led.app.hand.offers.insert(harness.clone(), options.clone());
    led.app.say(Event::Offer { harness, options });
}

#[test]
fn a_task_for_another_agent_takes_the_default_or_the_mode_that_asks_the_most() {
    // TEST_POINT: the main agent names no mode, and a task must not be freer than the user allows
    let mut led = led(1, |_| {});
    knows_modes(&mut led);
    let mode_of = |led: &Led, task: u64| led.record(task).picked().get(MODE).cloned();

    let strict = led.gives_new(json!({ "agent": "able" }));
    assert_eq!(led.record(strict).harness, "able");
    assert_eq!(
        mode_of(&led, strict),
        Some(OptionValue::Choice("ask".to_string()))
    );

    led.app.room.desk.store.change(|saved| {
        let default = ("able".to_string(), "free".to_string());
        saved.default_modes.extend([default]);
    });
    let by_default = led.gives_new(json!({ "agent": "able" }));
    assert_eq!(
        mode_of(&led, by_default),
        Some(OptionValue::Choice("free".to_string()))
    );
}
