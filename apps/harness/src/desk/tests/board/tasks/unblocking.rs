use serde_json::json;

use super::waiting::WAITING;
use super::{Led, led, text_of};
use crate::desk::Note;
use crate::desk::tests::LONGEST_WAIT;
use crate::desk::tests::board::{BoardAct, BoardLabel, WORKING, needs_you};
use crate::desk::tests::composing::failed;
use crate::instance::{Wants, start};
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::server::event::Event;
use crate::thread::ThreadId;

fn blocked() -> (Led, u64, u64) {
    let mut led = led(1, |_| {});
    let exporter = led.finished("Exporter");
    let notes = led.waits_for(&[exporter]);
    (led, exporter, notes)
}

impl Led {
    fn hears_from_app(&mut self, thread: u64, text: &str) {
        let room = &mut self.app.room;
        let requests = room.desk.store.requests().expect("a first one");
        let data = room.scratch.file("data");
        let text = text.to_string();
        let wants = Wants::Message {
            thread: crate::thread::ThreadId(thread),
            text,
        };
        std::thread::spawn(move || start(&data, &wants));
        let asked = requests.recv_timeout(LONGEST_WAIT).expect("a request");
        std::mem::forget(requests);
        room.note(Note::Started(asked));
        self.app.settle();
    }
}

#[test]
fn a_named_task_that_is_settled_or_removed_starts_nothing_and_start_now_does() {
    // TEST_POINT: R21
    for (is_removed, line, row) in [
        (false, "Exporter was settled", "settled before it was done"),
        (true, "Exporter was removed", "removed before it was done"),
    ] {
        let (mut led, exporter, notes) = blocked();
        led.app.does(if is_removed {
            Intent::Remove { thread: exporter }
        } else {
            Intent::Settle { thread: exporter }
        });
        assert_eq!(led.app.room.card_place(notes), WAITING);
        assert_eq!(led.line(notes), line);
        let mut led = led.restart();
        assert_eq!(led.line(notes), line);
        assert!(led.sent_to(notes).is_empty());

        led.acts(BoardAct::Start { thread: notes });
        led.acts(BoardAct::Start { thread: notes });
        assert_eq!(led.app.room.card_place(notes), WORKING);
        assert_eq!(led.sent_to(notes).len(), 1);
        assert!(led.last_sent_to(notes).context.contains(row));
    }
}

#[test]
fn an_agents_message_waits_behind_the_prompt_and_one_of_the_user_starts_it() {
    // TEST_POINT: R21
    let (mut led, _, notes) = blocked();
    led.writes(1, "go");
    let what = json!({ "kind": "sendMessage", "thread": notes, "text": "Name the icons" });
    let answer = led.app.call_by(1, &what);
    assert!(text_of(&answer).contains("has not started"), "{answer}");
    led.gives_to(notes);
    assert_eq!(led.app.room.card_place(notes), WAITING);
    assert!(led.sent_to(notes).is_empty());

    led.writes(notes, "Start with the fonts");
    let first = led.last_sent_to(notes).text;
    assert!(first.starts_with("<apparatus_task>"), "{first}");
    for _ in 0..3 {
        led.ends(notes);
    }
    let sent = led.sent_to(notes);
    assert_eq!(sent.len(), 4);
    assert!(sent[1].text.contains("Name the icons"));
    assert!(sent[2].text.contains("Look into it."));
    assert_eq!(sent[3].text, "Start with the fonts");
}

#[test]
fn a_message_of_another_app_starts_it_behind_the_prompt() {
    // TEST_POINT: R21, with and without its conversation open
    for is_open in [false, true] {
        let (mut led, _, notes) = blocked();
        if is_open {
            led.app.does(Intent::Open { thread: notes });
        }
        led.hears_from_app(notes, "Look at line 3");
        assert_eq!(led.sent_to(notes).len(), 1);
        assert!(led.last_sent_to(notes).text.contains("Look into it."));
        led.ends(notes);
        assert_eq!(led.sent_to(notes).len(), 2);
        assert_eq!(led.last_sent_to(notes).text, "Look at line 3");
    }
}

#[test]
fn one_that_was_settled_when_it_became_due_waits_for_start_now() {
    // TEST_POINT: R21
    let (mut led, exporter, notes) = blocked();
    led.app.does(Intent::Settle { thread: notes });
    if led.app.room.dialog().is_some() {
        led.app.room.decides(crate::link::intent::Decision::Confirm);
    }
    assert!(led.record(notes).is_settled());
    led.is_done(exporter);
    led.app.does(Intent::BringBack { thread: notes });
    let mut led = led.restart();
    assert_eq!(led.app.room.card_place(notes), WAITING);
    assert_eq!(led.line(notes), "Starts when you press Start now");
    assert!(led.sent_to(notes).is_empty());
    led.acts(BoardAct::Start { thread: notes });
    assert_eq!(led.sent_to(notes).len(), 1);
}

#[test]
fn its_prompt_can_be_edited_and_without_it_the_task_has_stopped() {
    // TEST_POINT: R21, step 9
    let (mut led, exporter, notes) = blocked();
    led.app.does(Intent::Open { thread: notes });
    let key = led.app.room.key(0);
    led.app.room.acts(BoxAct::Edit { key });
    led.is_done(exporter);
    assert!(led.sent_to(notes).is_empty());
    assert_eq!(
        led.line(notes),
        "Starts when you have finished editing its prompt"
    );
    led.app.does(Intent::Open { thread: notes });
    let text = "Write them short".to_string();
    led.app.room.acts(BoxAct::KeepEdit { key, text });
    led.app.settle();
    assert!(led.last_sent_to(notes).text.contains("Write them short"));

    let (mut led, exporter, notes) = blocked();
    led.app.does(Intent::Open { thread: notes });
    let key = led.app.room.key(0);
    led.app.room.acts(BoxAct::RemoveWaiting { key });
    assert_eq!(
        led.app.room.card_place(notes),
        needs_you(BoardLabel::Stopped)
    );
    assert_eq!(led.line(notes), "Its prompt was removed");
    led.is_done(exporter);
    assert!(led.sent_to(notes).is_empty());
}

#[test]
fn nothing_overtakes_a_prompt_that_is_edited_while_its_task_is_due() {
    // TEST_POINT: step 8
    let (mut led, exporter, notes) = blocked();
    led.app.does(Intent::Open { thread: notes });
    let key = led.app.room.key(0);
    led.app.room.acts(BoxAct::Edit { key });
    led.is_done(exporter);
    led.writes(notes, "Start with the fonts");
    led.writes(notes, "Then the icons");
    assert!(led.sent_to(notes).is_empty());
    assert_eq!(led.app.room.card_place(notes), WAITING);
    led.app.room.acts(BoxAct::RestoreEdit { key });
    led.app.settle();
    led.ends(notes);
    led.ends(notes);
    let sent = led.sent_to(notes);
    assert_eq!(sent.len(), 3);
    assert!(sent[0].text.starts_with("<apparatus_task>"));
    assert_eq!(sent[1].text, "Start with the fonts");
    assert_eq!(sent[2].text, "Then the icons");
}

#[test]
fn a_half_edited_prompt_is_not_sent_after_a_restart_until_the_user_starts_it() {
    // TEST_POINT: R20, R30, step 9
    for is_done_before in [true, false] {
        let (mut led, exporter, notes) = blocked();
        led.app.does(Intent::Open { thread: notes });
        let key = led.app.room.key(0);
        led.app.room.acts(BoxAct::Edit { key });
        let text = "Write them sh".to_string();
        led.app.room.acts(BoxAct::TypeEdit { key, text });
        if is_done_before {
            led.is_done(exporter);
        }
        let mut led = led.restart();
        if !is_done_before {
            led.is_done(exporter);
        }
        assert!(led.sent_to(notes).is_empty());
        assert_eq!(led.app.room.card_place(notes), WAITING);
        assert_eq!(led.line(notes), "Starts when you press Start now");
        led.acts(BoardAct::Start { thread: notes });
        assert_eq!(led.sent_to(notes).len(), 1);
    }
}

#[test]
fn a_prompt_whose_edit_is_closed_starts_by_itself_again() {
    // TEST_POINT: R20, step 9
    let (mut led, exporter, notes) = blocked();
    led.app.does(Intent::Open { thread: notes });
    let key = led.app.room.key(0);
    led.app.room.acts(BoxAct::Edit { key });
    led.app.room.acts(BoxAct::RestoreEdit { key });
    let mut led = led.restart();
    led.is_done(exporter);
    assert_eq!(led.sent_to(notes).len(), 1);
}

#[test]
fn a_start_that_fails_says_so_and_keeps_the_prompt() {
    // TEST_POINT: step 7, flow 3
    let in_failed = needs_you(BoardLabel::Failed);
    let (mut led, exporter, notes) = blocked();
    led.app.hand.holds_openings = true;
    led.is_done(exporter);
    led.app.say(Event::Opening {
        thread: ThreadId(notes),
    });
    led.app.update(notes, failed(true));
    assert_eq!(led.app.room.card_place(notes), in_failed);
    assert_eq!(led.line(notes), "The agent broke off.");
    assert_eq!(led.record(notes).unsent.queue.len(), 1);
    let mut led = led.restart();
    assert_eq!(led.app.room.card_place(notes), in_failed);
    assert!(led.sent_to(notes).is_empty());

    let (mut led, exporter, notes) = blocked();
    let harness = led.record(notes).harness.clone();
    let others: Vec<_> = super::AGENTS
        .into_iter()
        .filter(|(id, _)| *id != harness)
        .collect();
    led.app.room.offers_agents(&others);
    led.app.settle();
    led.is_done(exporter);
    assert_eq!(led.app.room.card_place(notes), in_failed);
    assert_eq!(led.record(notes).unsent.queue.len(), 1);
    assert!(led.sent_to(notes).is_empty());
}
