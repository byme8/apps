use flume::Receiver;

use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, flush_in};
use crate::desk::timers::Purpose;
use crate::desk::{Note, QuitBy};
use crate::link::change::Batch;
use crate::link::intent::{Decision, Intent};

const ASKED: &str =
    "ask Quit Harness? These threads are still working. Quitting stops them.\nThread 1";

impl Room {
    fn asks_to_quit(by: QuitBy) -> (Self, Receiver<Batch>) {
        let mut room = Self::with(2, Some(1));
        room.starts_turn("go");
        let batches = room.subscribes();
        room.note(Note::Quit { by });
        room.window_answers(&batches);
        assert_eq!(room.asked().1, "Quit Harness?");
        assert_eq!(room.hears_host(), ["come_forward"]);
        (room, batches)
    }

    fn window_answers(&mut self, batches: &Receiver<Batch>) {
        let shown: Vec<_> = batches.try_iter().collect();
        self.answers_flush(&shown, None);
    }

    fn draws(&mut self) {
        let (dialog, ..) = self.asked();
        self.does(Intent::Drawn { dialog });
    }

    fn looks(&mut self) {
        self.is_due(Purpose::QuitQuestion);
    }

    fn is_answered(&mut self, may_quit: bool) {
        let then = self.answers.lock().expect("no panic before").take();
        then.expect("a native question")(may_quit);
        self.pump();
    }

    fn told_natively(&mut self) {
        self.looks();
        assert!(self.dialog().is_none());
        let told = self.hears_host();
        assert!(
            matches!(&told[..], [asked] if asked.starts_with(ASKED)),
            "{told:?}"
        );
    }
}

#[test]
fn a_window_that_draws_the_question_and_answers_is_asked_for_as_long_as_it_takes() {
    let (mut room, batches) = Room::asks_to_quit(QuitBy::System);
    room.draws();
    for _ in 0..10 {
        room.window_answers(&batches);
        room.looks();
    }
    assert!(room.hears_host().is_empty());
    room.decides(Decision::Cancel);
    assert_eq!(room.hears_host(), ["refuse_quit"]);
    assert!(!room.desk.timers.has(Purpose::QuitQuestion));
}

#[test]
fn a_question_that_is_never_drawn_is_asked_natively() {
    let (mut room, batches) = Room::asks_to_quit(QuitBy::User);
    room.window_answers(&batches);
    room.told_natively();
    assert!(!room.desk.timers.has(Purpose::QuitQuestion));
    room.is_answered(false);
    assert_eq!(room.hears_host(), ["refuse_quit"]);
    room.note(Note::Quit { by: QuitBy::User });
    assert!(!room.desk.has_left());
}

#[test]
fn a_window_that_stops_answering_while_the_question_stands_is_not_waited_for() {
    let (mut room, batches) = Room::asks_to_quit(QuitBy::User);
    room.draws();
    room.window_answers(&batches);
    room.looks();
    assert!(flush_in(&batches.try_iter().collect::<Vec<_>>()).is_some());
    room.told_natively();
    room.is_answered(true);
    room.hears(1, ended());
    assert!(room.desk.has_left());
    assert_eq!(room.hears_host(), ["quit by User"]);
}

#[test]
fn a_logout_goes_on_when_nobody_answers_the_native_question() {
    let (mut room, _batches) = Room::asks_to_quit(QuitBy::System);
    room.told_natively();
    room.looks();
    room.is_due(Purpose::Finish);
    assert_eq!(room.hears_host(), ["stop_asking", "quit by System"]);
    room.is_answered(false);
    assert!(room.desk.has_left() && room.hears_host().is_empty());
}

#[test]
fn a_logout_during_the_native_question_of_a_quit_limits_it() {
    let (mut room, _batches) = Room::asks_to_quit(QuitBy::User);
    room.told_natively();
    room.note(Note::Quit { by: QuitBy::System });
    assert_eq!(room.hears_host(), ["come_forward"]);
    assert!(room.desk.timers.has(Purpose::QuitQuestion));
}

#[test]
fn a_page_that_came_back_is_asked_again() {
    let (mut room, _batches) = Room::asks_to_quit(QuitBy::System);
    room.draws();
    let batches = room.subscribes();
    room.draws();
    room.window_answers(&batches);
    room.looks();
    assert!(room.hears_host().is_empty());
    assert_eq!(room.asked().1, "Quit Harness?");
}
