use crate::desk::Note;
use crate::desk::tests::{MAIN, Room};
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::store::tests::support::png;
use crate::thread::ThreadId;

fn quitting(messages: &[&str]) -> Room {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    for message in messages {
        room.says(message);
    }
    room.to_agents();
    room
}

#[test]
fn letters_typed_into_a_waiting_message_while_harness_quits_are_kept() {
    let mut room = quitting(&["one", "two"]);
    let (first, second) = (room.key(0), room.key(1));
    room.acts(BoxAct::Edit { key: first });
    room.starts_to_quit();
    assert!(!room.desk.has_left());
    let text = "one, last".to_string();
    room.acts_quietly(BoxAct::TypeEdit { key: first, text });
    let room = room.finishes();
    assert_eq!(room.queued(), ["one, last", "two"]);
    assert_ne!(room.key(1), second);
    assert!(room.to_agents().is_empty());
}

#[test]
fn an_edit_that_is_kept_while_harness_quits_sends_nothing() {
    let mut room = quitting(&["one"]);
    let key = room.key(0);
    room.acts(BoxAct::Edit { key });
    room.starts_to_quit();
    let text = "one, kept".to_string();
    room.acts_quietly(BoxAct::KeepEdit { key, text });
    let room = room.finishes();
    assert_eq!(room.queued(), ["one, kept"]);
    assert!(room.message_box().queue.is_held);
    assert!(room.to_agents().is_empty());
}

#[test]
fn a_message_sent_while_harness_quits_is_kept_and_not_sent() {
    let mut room = quitting(&["one"]);
    room.has_picture(1);
    room.starts_to_quit();
    room.sends_quietly("at the end");
    let room = room.finishes();
    let texts = [room.queued().join("\n"), room.composed().1].join("\n");
    assert_eq!(texts.matches("at the end").count(), 1, "{texts}");
    assert!(room.to_agents().is_empty());
}

#[test]
fn a_picture_and_files_that_still_wait_at_a_quit_are_kept() {
    let mut room = Room::with(1, Some(1));
    room.pump();
    let file = room.has_file("a.txt", b"a");
    room.starts_to_quit();
    let (window, thread, number) = (MAIN, ThreadId(1), 1);
    let act = BoxAct::Upload { number };
    let intent = Intent::Compose { thread: 1, act };
    let files = vec![file];
    let bytes = png();
    for note in [
        Note::Intent { window, intent },
        Note::Bytes {
            window,
            thread,
            number,
            bytes,
        },
        Note::Copied { thread, files },
    ] {
        room.desk.inbox.send(note).expect("the desk is there");
    }
    let room = room.finishes();
    assert_eq!(room.images().len(), 1);
    assert_eq!(room.composed().1, "@a.txt");
}
