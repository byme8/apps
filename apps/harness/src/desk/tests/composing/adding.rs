use super::support::prompts;
use crate::desk::tests::Room;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::store::tests::support::png;

const NOT_ADDED: &str = "The image could not be added.";

fn two_waiting() -> Room {
    let mut room = Room::with(2, Some(1));
    room.announces(1);
    room.sends_quietly("one");
    room.announces(2);
    room.sends_quietly("two");
    room.intend(Intent::Typed(room.typed_in(1, "three")));
    assert_eq!(room.sent(), [""; 0]);
    assert_eq!(room.unsent(), "one\ntwo\nthree");
    room
}

#[test]
fn two_messages_that_wait_for_their_pictures_go_in_order_over_a_switch() {
    let mut room = two_waiting();
    room.switches_to(2);
    room.uploads_for(1, 1, png());
    room.adds();
    room.uploads_for(1, 2, png());
    room.adds();
    room.goes_to(1);
    assert_eq!(
        (room.sent(), room.queued()),
        (vec!["one".into()], vec!["two".into()])
    );
    assert_eq!(room.composed().1, "three");
    assert!(room.images().is_empty());
    let about = &room.message_box().queue.messages[0].about;
    assert_eq!(about.as_deref(), Some("1 image"));
    room.opens(1);
    assert_eq!(prompts(&room.to_agents()), ["one"]);
}

#[test]
fn a_message_waits_only_for_the_pictures_announced_before_it() {
    let mut room = Room::with(1, Some(1));
    room.announces(1);
    room.sends_quietly("one");
    room.announces(2);
    room.uploads(1, png());
    room.adds();
    assert_eq!(room.sent(), ["one"]);
    assert!(room.message_box().is_adding);
    room.uploads(2, png());
    room.adds();
    assert_eq!(room.images().len(), 1);
}

#[test]
fn a_refused_picture_gives_all_that_waits_back_in_order() {
    let mut room = two_waiting();
    room.uploads(1, b"broken".to_vec());
    room.adds();
    assert_eq!(room.composed().1, "one\ntwo\nthree");
    let expected = "This file is not an image Fake agent takes.";
    assert_eq!(room.message_box().problem.as_deref(), Some(expected));

    room.uploads(2, png());
    room.adds();
    assert_eq!(room.images().len(), 1);
    assert_eq!((room.sent(), room.message_box().settled), (vec![], 2));
}

#[test]
fn an_upload_that_is_given_up_gives_the_message_back() {
    let mut room = Room::with(1, Some(1));
    let picture = room.has_picture(1);
    room.announces(2);
    room.sends_quietly("look");
    assert!(room.images().is_empty());
    room.acts_quietly(BoxAct::GiveUpUpload { number: 2 });
    let shown = room.message_box();
    assert_eq!((shown.settled, shown.is_adding), (2, false));
    assert_eq!(shown.problem.as_deref(), Some(NOT_ADDED));
    assert_eq!(room.composed().1, "look");
    assert_eq!(room.images(), [picture.0]);
}

#[test]
fn a_quit_keeps_the_messages_that_wait_and_the_pictures_that_are_ready() {
    let mut room = two_waiting();
    room.uploads(1, png());
    room.starts_to_quit();
    let room = room.finishes();
    assert_eq!(room.composed().1, "one\ntwo\nthree");
    assert_eq!(room.sent(), [""; 0]);
    assert!(room.to_agents().is_empty());
}

#[test]
fn a_picture_that_is_ready_while_harness_quits_is_kept() {
    let mut room = Room::with(1, Some(1));
    room.announces(1);
    room.uploads(1, png());
    room.sends_quietly("look");
    room.starts_to_quit();
    while !room.notes.drain().any(|note| {
        let is_it = matches!(note, crate::desk::Note::Added { .. });
        if is_it {
            room.desk.take(note);
        }
        is_it
    }) {
        std::thread::yield_now();
    }
    let room = room.finishes();
    assert_eq!(room.composed().1, "look");
    assert_eq!(room.images().len(), 1);
}

#[test]
fn a_draft_with_nothing_but_a_picture_on_its_way_stays() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    room.announces(1);
    room.switches_to(1);
    assert!(room.record(draft).is_some());
    room.desk.drop_closed();
    assert!(room.talk_of(draft).is_adding());

    room.uploads_for(draft, 1, png());
    room.adds();
    room.goes_to(draft);
    assert_eq!(room.images().len(), 1);
    let room = room.quits();
    let kept = &room.record(draft).expect("the draft").unsent.images;
    assert_eq!(kept.len(), 1);
}

#[test]
fn a_page_that_loads_again_settles_what_was_on_its_way() {
    let mut room = Room::with(1, Some(1));
    room.announces(4);
    room.sends_quietly("look");
    let _batches = room.subscribes();
    let shown = room.message_box();
    assert_eq!((shown.settled, shown.is_adding), (4, false));
    assert_eq!(shown.problem.as_deref(), Some(NOT_ADDED));
    assert_eq!(room.composed().1, "look");
    room.uploads(4, png());
    room.pump();
    assert!(room.images().is_empty());
}

#[test]
fn a_picture_for_a_thread_that_was_removed_leaves_no_file() {
    let mut room = Room::with(2, Some(1));
    room.announces(1);
    room.uploads(1, png());
    room.desk.remove(&[crate::thread::ThreadId(1)]);
    room.adds();
    assert!(room.desk.store.conversations().flush(super::LONGEST_WAIT));
    let folder = room.image_file("");
    let left = std::fs::read_dir(folder).map_or(0, Iterator::count);
    assert_eq!(left, 0);
}
