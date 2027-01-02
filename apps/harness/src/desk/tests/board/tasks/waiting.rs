use serde_json::json;

use super::{Led, led};
use crate::desk::tests::board::{BoardAct, BoardLabel, DONE, Place, WORKING, needs_you};
use crate::link::around::board::{BoardColumn, BoardPlace};
use crate::link::intent::Intent;

pub(super) const WAITING: Place = (BoardColumn::Parked, Some(BoardLabel::Waiting));

impl Led {
    pub(super) fn finished(&mut self, title: &str) -> u64 {
        let thread = self.gives_new(json!({ "title": title }));
        self.finishes(thread, &format!("{title} is repaired"));
        thread
    }

    pub(super) fn finishes(&mut self, thread: u64, line: &str) {
        self.reports(thread, "check", line);
        self.ends(thread);
    }

    pub(super) fn waits_for(&mut self, after: &[u64]) -> u64 {
        self.gives_new(json!({ "title": "Release notes", "after": after }))
    }

    pub(super) fn acts(&mut self, act: BoardAct) {
        self.app.room.at_board(act);
        self.app.settle();
    }

    pub(super) fn is_done(&mut self, thread: u64) {
        let to = BoardPlace::Done;
        self.acts(BoardAct::Move { thread, to });
        assert_eq!(self.app.room.card_place(thread), DONE);
    }

    pub(super) fn line(&mut self, thread: u64) -> String {
        self.app.room.card(thread).line
    }

    pub(super) fn agents_of(&self, wanted: u64) -> usize {
        use crate::server::command::Command;
        let heard = self.app.hand.heard.iter();
        let about = heard.filter(|command| match command {
            Command::Create { thread, .. } | Command::Resume { thread, .. } => thread.0 == wanted,
            _ => false,
        });
        about.count()
    }
}

#[test]
fn a_waiting_task_has_no_agent_also_while_it_is_open_and_after_a_restart() {
    // TEST_POINT: R20, R30, R12
    let mut led = led(1, |_| {});
    let exporter = led.finished("Exporter");
    let notes = led.waits_for(&[exporter, exporter]);
    assert_eq!(led.app.room.card_place(notes), WAITING);
    assert_eq!(led.line(notes), "Starts after Exporter");
    let card = led.app.room.card(notes);
    assert!(card.can_start && !card.can_move);
    for to in [BoardPlace::Done, BoardPlace::Parked, BoardPlace::NeedsYou] {
        led.acts(BoardAct::Move { thread: notes, to });
        assert_eq!(led.app.room.card_place(notes), WAITING);
    }

    let listed = led.app.call_by(led.main, &json!({ "kind": "listThreads" }));
    let text = listed["text"].as_str().expect("the list");
    assert!(
        text.contains("“Release notes”: waiting for “Exporter”."),
        "{text}"
    );

    led.app.does(Intent::Open { thread: notes });
    assert_eq!((led.agents_of(notes), led.sent_to(notes).len()), (0, 0));

    let mut led = led.restart();
    led.app.does(Intent::Open { thread: notes });
    assert_eq!(led.app.room.card_place(notes), WAITING);
    assert_eq!((led.agents_of(notes), led.sent_to(notes).len()), (0, 0));
}

#[test]
fn it_starts_once_both_are_done_in_either_order() {
    // TEST_POINT: R20
    for is_turned in [false, true] {
        let mut led = led(1, |_| {});
        let mut named = [led.finished("Exporter"), led.finished("Icons")];
        let notes = led.waits_for(&named);
        assert_eq!(led.line(notes), "Starts after Exporter and Icons");
        if is_turned {
            named.reverse();
        }
        led.is_done(named[0]);
        assert_eq!(led.app.room.card_place(notes), WAITING);
        assert!(led.sent_to(notes).is_empty());

        led.is_done(named[1]);
        assert_eq!(led.app.room.card_place(notes), WORKING);
        assert_eq!((led.agents_of(notes), led.sent_to(notes).len()), (1, 1));
        let sent = led.last_sent_to(notes);
        assert!(sent.text.contains("Look into it."), "{}", sent.text);
        for row in ["done: Exporter is repaired", "done: Icons is repaired"] {
            assert!(sent.context.contains(row), "{}", sent.context);
        }
    }
}

#[test]
fn one_that_works_again_still_counts_as_done() {
    // TEST_POINT: R20
    let mut led = led(1, |_| {});
    let (exporter, icons) = (led.finished("Exporter"), led.finished("Icons"));
    let notes = led.waits_for(&[exporter, icons]);
    led.is_done(icons);
    led.writes(icons, "Once more");
    led.reports(icons, "decide", "Keep the old ones?");
    led.ends(icons);
    assert_eq!(led.line(notes), "Starts after Exporter");
    led.is_done(exporter);
    assert_eq!(led.app.room.card_place(notes), WORKING);
    let context = led.last_sent_to(notes).context;
    assert!(
        context.contains("was done, and now") && context.contains("Keep the old ones?"),
        "{context}"
    );
}

#[test]
fn it_starts_at_once_when_all_were_done_before_the_call() {
    // TEST_POINT: R20
    let mut led = led(1, |_| {});
    let named = [led.finished("Exporter"), led.finished("Icons")];
    named.into_iter().for_each(|thread| led.is_done(thread));
    let notes = led.waits_for(&named);
    assert_eq!(led.app.room.card_place(notes), WORKING);
    assert_eq!(led.sent_to(notes).len(), 1);
    assert!(
        led.last_sent_to(notes)
            .context
            .contains("Icons is repaired")
    );
    led.finishes(notes, "Written");
    led.writes(notes, "And shorter");
    assert!(
        !led.last_sent_to(notes)
            .context
            .contains("Icons is repaired")
    );
}

#[test]
fn with_the_mode_off_done_starts_it_and_so_does_start_now() {
    // TEST_POINT: R29
    let mut led = led(1, |_| {});
    let (exporter, icons) = (led.finished("Exporter"), led.finished("Icons"));
    let first = led.waits_for(&[exporter]);
    let second = led.waits_for(&[icons]);
    led.acts(BoardAct::Switch { is_on: false });
    led.acts(BoardAct::Move {
        thread: exporter,
        to: BoardPlace::Done,
    });
    assert_eq!(led.sent_to(first).len(), 1);
    assert!(led.sent_to(second).is_empty());
    led.acts(BoardAct::Start { thread: second });
    assert_eq!(led.sent_to(second).len(), 1);
    assert!(led.last_sent_to(second).context.contains("not done yet"));
}

#[test]
fn what_a_crash_kept_from_starting_starts_once_at_the_next_start() {
    // TEST_POINT: R20, R30
    let mut led = led(1, |_| {});
    let exporter = led.finished("Exporter");
    let notes = led.waits_for(&[exporter]);
    led.app.hand.holds_openings = true;
    led.is_done(exporter);
    assert_eq!(led.agents_of(notes), 1);
    assert!(led.sent_to(notes).is_empty());

    let mut led = led.restart();
    assert_eq!(led.sent_to(notes).len(), 1);
    assert_eq!(led.app.room.card_place(notes), WORKING);
    led.finishes(notes, "Written");

    let mut led = led.restart();
    assert!(led.sent_to(notes).is_empty());
    assert_eq!(led.app.room.card_place(notes), needs_you(BoardLabel::Check));
}
