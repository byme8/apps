use crate::desk::tests::Room;
use crate::desk::tests::support::flush_in;
use crate::link::intent::{Decision, Intent};
use crate::link::threads::Mark;
use crate::server::command::Command;

#[test]
fn a_working_thread_is_removed_only_after_a_question() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.to_agents();
    room.does(Intent::Remove { thread: 1 });
    let (_, title, sentences) = room.asked();
    assert_eq!(title, "Remove this thread?");
    let stops = "Thread 1 is still working. Removing stops it.";
    let erases = "Its conversation is erased for good.";
    assert_eq!(sentences, [stops, erases]);
    room.decides(Decision::Cancel);
    assert!(room.dialog().is_none());
    assert_eq!(room.mark(1), Mark::Working);
    assert!(room.to_agents().is_empty());

    room.does(Intent::Remove { thread: 1 });
    room.decides(Decision::Confirm);
    let told = room.to_agents();
    assert!(matches!(told[0], Command::Interrupt { thread } if thread.0 == 1));
    assert!(matches!(told[1], Command::Close { thread } if thread.0 == 1));
    assert!(room.record(1).is_none());
    assert_eq!(room.open(), None);
    assert!(room.record(2).is_some());
}

#[test]
fn a_removed_open_thread_gives_way_to_the_one_before() {
    let mut room = Room::with(3, Some(1));
    room.goes_to(3);
    room.goes_to(2);
    room.does(Intent::Remove { thread: 2 });
    assert_eq!(room.open(), Some(3));
    assert_eq!(room.desk.store.saved().open.map(|open| open.0), Some(3));
}

#[test]
fn a_draft_with_text_is_discarded_only_after_a_question() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    room.does(Intent::Typed(room.typed_in(draft, "idea")));
    room.does(Intent::Remove { thread: draft });
    assert_eq!(room.asked().1, "Discard this draft?");
    assert_eq!(room.asked().2, ["Its text is deleted."]);
    room.decides(Decision::Confirm);
    assert!(room.record(draft).is_none());
    assert_eq!(room.open(), Some(1));
}

#[test]
fn letters_on_their_way_turn_a_silent_removal_into_a_question() {
    let mut room = Room::with(2, Some(1));
    let batches = room.subscribes();
    room.intend(Intent::Remove { thread: 1 });
    let shown: Vec<_> = batches.try_iter().collect();
    assert!(room.record(1).is_some());
    room.answers_flush(&shown, Some(room.typed_in(1, "wait")));
    assert_eq!(room.asked().1, "Remove this thread?");
    room.decides(Decision::Cancel);
    assert_eq!(room.composed().1, "wait");
}

#[test]
fn a_removal_during_a_flush_is_done_after_it_and_not_lost() {
    let mut room = Room::with(3, Some(1));
    room.does(Intent::New { folder: None });
    let batches = room.subscribes();
    room.intend(Intent::Open { thread: 2 });
    room.intend(Intent::Remove { thread: 2 });
    assert!(room.record(2).is_some());

    let first: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&first, None);
    let second: Vec<_> = batches.try_iter().collect();
    assert!(flush_in(&second).is_some());
    room.answers_flush(&second, None);
    assert!(room.record(2).is_none());
    assert_eq!(room.open(), Some(1));
}

#[test]
fn an_answer_to_an_older_question_does_nothing() {
    let mut room = Room::with(2, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "keep me")));
    room.does(Intent::Remove { thread: 1 });
    let (dialog, ..) = room.asked();
    room.does(Intent::Remove { thread: 2 });
    assert_eq!(room.asked().0, dialog);
    room.decides(Decision::Cancel);
    room.does(Intent::Remove { thread: 1 });
    let choice = Decision::Confirm;
    room.does(Intent::Decide { dialog, choice });
    assert!(room.record(1).is_some());
    assert!(room.dialog().is_some());
}

#[test]
fn a_name_is_checked_and_what_was_typed_stays_in_the_dialog() {
    use crate::link::threads::Dialog;
    let mut room = Room::with(1, Some(1));
    room.does(Intent::Rename { thread: 1 });
    let Some(Dialog::Name { number, text, .. }) = room.dialog().cloned() else {
        panic!("a name dialog");
    };
    assert_eq!(text, "Thread 1");
    let long = "x".repeat(81);
    let (dialog, text) = (number, long.clone());
    room.does(Intent::Name { dialog, text });
    let Some(Dialog::Name { text, problem, .. }) = room.dialog().cloned() else {
        panic!("the dialog stays");
    };
    assert_eq!(text, long);
    assert_eq!(
        problem.as_deref(),
        Some("A name has at most 80 characters.")
    );

    let text = "  New   name ".to_string();
    room.does(Intent::Name { dialog, text });
    assert!(room.dialog().is_none());
    let record = room.record(1).expect("the thread");
    assert_eq!(record.title.as_deref(), Some("New name"));
    assert!(record.has_given_title);
}
