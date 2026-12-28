use crate::desk::tests::Room;
use crate::desk::timers::Purpose;
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::thread::ThreadId;

#[test]
fn a_new_thread_lies_in_the_folder_of_the_open_one_and_a_blank_one_is_used_again() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    let project = room.scratch.file("project");
    let record = room.record(draft).expect("a draft");
    assert_eq!((&record.folder, &*record.harness), (&project, "fake"));
    room.does(Intent::New { folder: None });
    assert_eq!(room.thread(), draft);

    room.does(Intent::Typed(room.typed_in(draft, "idea")));
    room.does(Intent::New { folder: None });
    assert_ne!(room.thread(), draft);
    assert_eq!(room.kept_text(draft), "idea");
}

#[test]
fn a_draft_in_another_folder_does_not_take_the_blank_one() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    let folder = Some(room.scratch.file("other").display().to_string());
    room.does(Intent::New { folder });
    assert_ne!(room.thread(), draft);
    assert!(room.record(draft).is_none());
}

#[test]
fn every_draft_made_before_the_agents_are_known_gets_one() {
    let mut room = Room::new();
    let first = room.thread();
    room.intend(Intent::Typed(room.typed_in(first, "one")));
    room.intend(Intent::New { folder: None });
    let second = room.thread();
    assert_ne!(first, second);
    room.serves();
    for thread in [first, second] {
        assert_eq!(room.record(thread).expect("a draft").harness, "fake");
    }
}

#[test]
fn a_message_sent_while_the_conversation_is_read_goes_after_a_switch() {
    let mut room = Room::with(12, Some(1));
    room.intend(Intent::Open { thread: 2 });
    room.intend(Intent::Send(room.typed_in(2, "at once")));
    for thread in 3..=12 {
        room.intend(Intent::Open { thread });
    }
    room.intend(Intent::Open { thread: 1 });
    room.pump();
    let told = room.to_agents();
    let created =
        |command: &Command| matches!(command, Command::Create { thread, .. } if thread.0 == 2);
    assert!(told.iter().any(created));
    room.opens(2);
    let told = room.to_agents();
    let sent =
        |command: &Command| matches!(command, Command::Prompt { text, .. } if text == "at once");
    assert!(told.iter().any(sent));
    assert_eq!(room.mark(2), Mark::Working);
}

#[test]
fn a_draft_that_is_sent_becomes_a_thread_with_a_title() {
    let mut room = Room::new();
    room.serves();
    let draft = room.thread();
    room.starts_turn("Build the list\nwith care");
    let record = room.record(draft).expect("the thread");
    assert!(record.started);
    assert_eq!(record.title.as_deref(), Some("Build the list"));
    let told = Purpose::SaveUnsent(ThreadId(draft));
    assert!(!room.desk.timers.has(told));
}
