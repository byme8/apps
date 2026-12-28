use std::path::PathBuf;

use crate::desk::Note;
use crate::desk::tests::Room;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::{Intent, Typed};
use crate::thread::ThreadId;

fn inserted(room: &Room, thread: u64, composed: u32, text: &str) -> Intent {
    let number = 1;
    let typed = Typed {
        thread,
        composed,
        text: text.to_string(),
    };
    let act = BoxAct::Inserted { number, typed };
    assert!(room.record(thread).is_some());
    Intent::Compose { thread, act }
}

fn late(text: &str) -> Typed {
    Typed {
        thread: 1,
        composed: 1,
        text: text.to_string(),
    }
}

fn copied(room: &mut Room, thread: u64, files: Vec<PathBuf>) {
    let thread = ThreadId(thread);
    room.desk.take(Note::Copied { thread, files });
    room.adds();
}

fn offered() -> Room {
    let mut room = Room::with(2, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "see")));
    let file = room.has_file("a.txt", b"a");
    copied(&mut room, 1, vec![file]);
    let inserts = room.message_box().inserts;
    assert_eq!((inserts[0].number, &*inserts[0].text), (1, "@a.txt"));
    room
}

#[test]
fn an_insert_is_dropped_when_the_page_has_put_it_in() {
    let mut room = offered();
    room.does(inserted(&room, 1, 1, "see @a.txt "));
    assert!(room.message_box().inserts.is_empty());
    assert_eq!(room.composed(), (1, "see @a.txt ".to_string()));
}

#[test]
fn an_insert_without_an_answer_is_at_the_end_after_a_switch_and_a_late_answer_keeps_each_letter() {
    let mut room = offered();
    room.goes_to(2);
    assert_eq!(room.kept_text(1), "see\n@a.txt");
    room.does(Intent::Typed(late("seen")));
    room.goes_to(1);
    assert_eq!(room.composed().1, "seen\n@a.txt");
    room.goes_to(2);
    room.does(inserted(&room, 1, 1, "see @a.txt and more"));
    room.goes_to(1);
    assert_eq!(room.composed().1, "see @a.txt and more");
    assert!(room.message_box().inserts.is_empty());
}

#[test]
fn an_insert_without_an_answer_is_at_the_end_when_the_page_loads_again_or_harness_quits() {
    let mut room = offered();
    let _batches = room.subscribes();
    assert_eq!(room.composed().1, "see\n@a.txt");
    assert!(room.message_box().inserts.is_empty());

    let room = offered().quits();
    assert_eq!(room.composed().1, "see\n@a.txt");
}

#[test]
fn an_answer_that_comes_while_harness_quits_is_taken() {
    let mut room = offered();
    room.starts_turn("go");
    let file = room.has_file("b.txt", b"b");
    copied(&mut room, 1, vec![file]);
    let insert = room.message_box().inserts.pop().expect("an insert");
    room.starts_to_quit();
    let typed = room.typed_in(1, "with @b.txt inside");
    let number = insert.number;
    room.acts_quietly(BoxAct::Inserted { number, typed });
    let room = room.finishes();
    let text = room.composed().1;
    assert_eq!(text.matches("@b.txt").count(), 1, "{text}");
    assert!(text.contains("with @b.txt inside"));
}

#[test]
fn a_file_for_a_thread_that_is_not_shown_goes_to_the_end_of_its_draft() {
    let mut room = Room::with(2, Some(1));
    let file = room.has_file("a.txt", b"a");
    copied(&mut room, 2, vec![file]);
    assert_eq!(room.quits().kept_text(2), "@a.txt");
}

#[test]
fn a_file_for_a_message_that_was_sent_goes_with_it() {
    let mut room = Room::with(1, Some(1));
    room.pump();
    let file = room.has_file("a.txt", b"a");
    let (thread, files) = (ThreadId(1), vec![file]);
    room.desk.take(Note::Copied { thread, files });
    room.sends_quietly("read");
    room.adds();
    assert_eq!(room.sent(), ["read @a.txt"]);
    assert_eq!(room.composed().1, "");
}
