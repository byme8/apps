use crate::desk::tests::Room;
use crate::desk::tests::support::flush_in;
use crate::desk::timers::Purpose;
use crate::link::intent::{Intent, Typed};
use crate::thread::ThreadId;

fn with_a_draft() -> (Room, u64) {
    let mut room = Room::with(3, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    assert_eq!(draft, 4);
    (room, draft)
}

#[test]
fn a_blank_draft_that_is_left_is_swept_at_once_without_a_page() {
    let (mut room, draft) = with_a_draft();
    room.goes_to(2);
    assert!(room.record(draft).is_none());
    assert!(!room.desk.talks.contains_key(&ThreadId(draft)));
}

#[test]
fn a_draft_with_letters_typed_during_the_switch_stays_with_all_of_them() {
    let (mut room, draft) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    let shown: Vec<_> = batches.try_iter().collect();
    assert_eq!(shown.len(), 3);
    assert_eq!(flush_in(&shown[..2]), None);
    assert!(room.record(draft).is_some());

    room.intend(Intent::Typed(room.typed_in(draft, "late letters")));
    room.answers_flush(&shown, None);
    room.goes_to(draft);
    assert_eq!(room.composed().1, "late letters");
}

#[test]
fn letters_that_come_with_the_answer_itself_keep_the_draft() {
    let (mut room, draft) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, Some(room.typed_in(draft, "in the answer")));
    room.is_due(Purpose::SaveUnsent(ThreadId(draft)));
    assert_eq!(room.kept_text(draft), "in the answer");
}

#[test]
fn a_draft_is_swept_when_the_page_says_that_nothing_waits() {
    let (mut room, draft) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, None);
    assert!(room.record(draft).is_none());
}

#[test]
fn a_page_that_does_not_answer_keeps_the_draft_and_its_late_text() {
    let (mut room, draft) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    let number = flush_in(&batches.try_iter().collect::<Vec<_>>()).expect("a flush");
    room.flush_ends();
    assert!(room.record(draft).is_some());

    let typed = Some(room.typed_in(draft, "after 250 ms"));
    room.does(Intent::Flushed { number, typed });
    room.is_due(Purpose::SaveUnsent(ThreadId(draft)));
    assert_eq!(room.kept_text(draft), "after 250 ms");
}

#[test]
fn a_draft_opened_again_before_the_answer_is_not_swept() {
    let (mut room, draft) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    room.intend(Intent::Open { thread: draft });
    room.intend(Intent::Open { thread: 3 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, None);
    assert!(room.record(draft).is_some());

    room.intend(Intent::Typed(room.typed_in(draft, "second stay")));
    let again: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&again, None);
    room.goes_to(draft);
    assert_eq!(room.composed().1, "second stay");
}

#[test]
fn a_draft_left_during_a_flush_waits_for_a_flush_of_its_own() {
    let (mut room, first) = with_a_draft();
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    room.intend(Intent::New { folder: None });
    let second = room.thread();
    room.intend(Intent::Open { thread: 3 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, None);
    assert!(room.record(first).is_none());
    assert!(room.record(second).is_some());

    let again: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&again, None);
    assert!(room.record(second).is_none());
}

#[test]
fn text_for_a_talk_that_was_dropped_still_reaches_its_thread() {
    let mut room = Room::with(12, Some(1));
    for thread in 2..=12 {
        room.goes_to(thread);
    }
    assert!(!room.desk.talks.contains_key(&ThreadId(1)));
    room.does(Intent::Typed(Typed {
        thread: 1,
        composed: 1,
        text: "very late".to_string(),
    }));
    room.is_due(Purpose::SaveUnsent(ThreadId(1)));
    assert_eq!(room.kept_text(1), "very late");
}

#[test]
fn text_typed_before_a_switch_is_saved_with_the_switch_and_shown_after_the_way_back() {
    let mut room = Room::with(2, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "half a thought")));
    room.goes_to(2);
    assert_eq!(room.kept_text(1), "half a thought");
    assert_eq!(room.composed().1, "");
    room.goes_to(1);
    assert_eq!(room.composed().1, "half a thought");
}

#[test]
fn typing_without_a_pause_is_saved_after_the_first_key() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "a")));
    let due = room.desk.timers.next();
    room.does(Intent::Typed(room.typed_in(1, "ab")));
    assert_eq!(room.desk.timers.next(), due);
}
