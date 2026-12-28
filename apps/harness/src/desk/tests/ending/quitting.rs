use std::time::{Duration, Instant};

use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, said};
use crate::desk::timers::Purpose;
use crate::desk::{Note, QuitBy, leave};
use crate::link::intent::{Decision, Intent};
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::store::tests::support::Scratch;

const UNSENT: &str = "Ще не надіслано";
const LONGEST_STOP: Duration = Duration::from_secs(2);

fn working() -> Room {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.does(Intent::Typed(room.typed_in(1, UNSENT)));
    room.to_agents();
    room
}

fn quit(room: &mut Room) {
    room.does(Intent::Quit);
}

fn has_quit(room: &Room) -> bool {
    assert_eq!(room.desk.has_left(), room.desk.connection.is_none());
    room.desk.has_left()
}

fn kept_after_restart(room: Room) -> String {
    room.restart().kept_text(1)
}

#[test]
fn harness_quits_at_once_when_nothing_works() {
    let mut room = Room::with(2, Some(1));
    room.does(Intent::Typed(room.typed_in(1, UNSENT)));
    quit(&mut room);
    assert!(room.dialog().is_none());
    assert!(has_quit(&room));
    assert_eq!(room.hears_host(), ["quit by User"]);
    assert_eq!(kept_after_restart(room), UNSENT);
}

#[test]
fn a_quit_waits_for_the_text_that_was_just_typed() {
    let mut room = Room::with(2, Some(1));
    let batches = room.subscribes();
    quit(&mut room);
    assert!(!has_quit(&room));
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, Some(room.typed_in(1, UNSENT)));
    assert!(has_quit(&room));
    assert_eq!(kept_after_restart(room), UNSENT);
}

#[test]
fn a_quit_before_the_list_is_read_keeps_what_was_typed() {
    let scratch = Scratch::new();
    let folder = scratch.path().to_path_buf();
    let mut room = Room::before_the_list(scratch, Some(folder));
    let batches = room.subscribes();
    quit(&mut room);
    assert!(!has_quit(&room));
    room.reads_the_list();
    let shown: Vec<_> = batches.try_iter().collect();
    let typed = room.typed_in(room.thread(), UNSENT);
    room.answers_flush(&shown, Some(typed));
    assert!(has_quit(&room));
    let room = room.restart();
    assert_eq!(room.kept_text(room.thread()), UNSENT);
}

#[test]
fn a_list_that_is_never_read_does_not_hold_the_quit() {
    let mut room = Room::before_the_list(Scratch::new(), None);
    quit(&mut room);
    assert!(!has_quit(&room));
    room.is_due(Purpose::QuitUnlisted);
    assert!(has_quit(&room));
}

#[test]
fn a_page_that_does_not_answer_does_not_hold_the_quit() {
    let mut room = Room::with(1, Some(1));
    let _batches = room.subscribes();
    quit(&mut room);
    room.flush_ends();
    assert!(has_quit(&room));
}

#[test]
fn text_that_lies_in_the_inbox_when_the_last_agent_stops_is_kept() {
    let mut room = working();
    quit(&mut room);
    let (dialog, ..) = room.asked();
    let choice = Decision::Confirm;
    room.intend(Intent::Decide { dialog, choice });
    let intent = Intent::Typed(room.typed_in(1, "the very last"));
    let window = crate::desk::tests::MAIN;
    let _ = room.desk.inbox.send(Note::Intent { window, intent });
    let update = serde_json::from_value(ended()).expect("an update");
    let thread = crate::thread::ThreadId(1);
    room.desk
        .route(crate::server::event::Event::Update { thread, update });
    room.desk.leave_when_stopped(&room.notes);
    assert!(has_quit(&room));
    assert_eq!(kept_after_restart(room), "the very last");
}

#[test]
fn cancel_keeps_the_working_thread_and_the_text() {
    let mut room = working();
    quit(&mut room);
    let (_, title, sentences) = room.asked();
    assert_eq!(title, "Quit Harness?");
    let why = "These threads are still working. Quitting stops them.";
    assert_eq!(sentences, [why]);
    room.decides(Decision::Cancel);
    assert_eq!(room.hears_host(), ["come_forward", "refuse_quit"]);
    assert!(room.dialog().is_none() && !has_quit(&room));
    assert!(room.to_agents().is_empty());
    room.hears(1, said("Still here."));
    assert_eq!(room.mark(1), Mark::Working);
    assert_eq!(room.composed().1, UNSENT);
}

#[test]
fn confirming_stops_the_threads_before_the_quit() {
    let mut room = working();
    quit(&mut room);
    room.decides(Decision::Confirm);
    let told = room.to_agents();
    assert!(matches!(told[..], [Command::Interrupt { thread }] if thread.0 == 1));
    assert!(!has_quit(&room));

    room.hears(1, said("The last words."));
    room.hears(1, ended());
    assert!(has_quit(&room));
    let room = room.restart();
    assert_eq!(room.kept_text(1), UNSENT);
    assert_eq!(room.said_by(1), ["go", "The last words."]);
}

#[test]
fn an_agent_that_does_not_stop_does_not_hold_the_quit() {
    let mut room = working();
    quit(&mut room);
    room.decides(Decision::Confirm);
    assert!(!has_quit(&room));
    let last = room.desk.timers.next().expect("a limit");
    assert!(last <= std::time::Instant::now() + LONGEST_STOP);
    room.is_due(Purpose::Finish);
    assert!(has_quit(&room));
    assert_eq!(kept_after_restart(room), UNSENT);
}

#[test]
fn a_message_sent_while_harness_stops_goes_back_into_the_box() {
    let mut room = working();
    quit(&mut room);
    room.decides(Decision::Confirm);
    room.to_agents();
    room.does(Intent::Send(room.typed_in(1, "too late")));
    assert!(room.to_agents().is_empty());
    room.hears(1, ended());
    assert!(has_quit(&room));
    assert_eq!(kept_after_restart(room), "too late");
}

#[test]
fn every_busy_thread_is_named_and_stopped_and_a_second_quit_asks_no_second_question() {
    let mut room = Room::with(3, Some(1));
    room.starts_turn("one");
    room.goes_to(2);
    room.starts_turn("two");
    room.to_agents();
    quit(&mut room);
    let (number, ..) = room.asked();
    room.note(Note::Quit { by: QuitBy::System });
    assert_eq!(room.asked().0, number);
    room.decides(Decision::Confirm);
    assert_eq!(room.to_agents().len(), 2);
    room.hears(1, ended());
    assert!(!has_quit(&room));
    room.hears(2, ended());
    assert!(has_quit(&room));
    let told = room.hears_host();
    assert_eq!(told, ["come_forward", "come_forward", "quit by System"]);
}

#[test]
fn a_quit_during_a_flush_comes_last() {
    let mut room = Room::with(2, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    room.intend(Intent::Quit);
    room.intend(Intent::Remove { thread: 2 });
    for _ in 0..2 {
        assert!(!has_quit(&room));
        let shown: Vec<_> = batches.try_iter().collect();
        room.answers_flush(&shown, None);
    }
    assert!(has_quit(&room));
    let room = room.restart();
    assert!(room.record(draft).is_none() && room.record(2).is_none());
    assert_eq!(room.open(), Some(1));
}

#[test]
fn an_end_that_comes_when_the_desk_is_already_gone_does_not_wait() {
    let (desk, notes) = flume::unbounded();
    let gone = std::thread::spawn(move || {
        while notes.is_empty() {
            std::thread::yield_now();
        }
    });
    let begun = std::time::Instant::now();
    crate::desk::leave(&desk, crate::desk::tests::LONGEST_WAIT);
    assert!(begun.elapsed() < LONGEST_STOP);
    gone.join().expect("the desk has ended");
    crate::desk::leave(&desk, crate::desk::tests::LONGEST_WAIT);
    assert!(begun.elapsed() < LONGEST_STOP);
}

#[test]
fn the_end_that_cannot_be_refused_asks_nothing_and_saves() {
    let mut room = working();
    let (left, waiting) = flume::bounded(1);
    room.note(Note::Leave(left));
    assert!(room.dialog().is_none());
    room.hears(1, ended());
    assert!(waiting.try_recv().is_ok());
    assert!(room.hears_host().is_empty());
    assert_eq!(kept_after_restart(room), UNSENT);
}

#[test]
fn a_leave_that_the_desk_no_longer_hears_is_not_waited_for() {
    let (inbox, notes) = flume::unbounded();
    let start = Instant::now();
    let ends = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        drop(notes);
    });
    leave(&inbox, Duration::from_secs(20));
    ends.join().unwrap();
    assert!(start.elapsed() < Duration::from_secs(5));
}
