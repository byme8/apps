use std::fs;

use super::support::prompts;
use crate::desk::note::Moved;
use crate::desk::tests::{MAIN, Room};
use crate::desk::{Note, WindowName};
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::store::tests::support::png;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

fn text_only() -> Room {
    let mut room = Room::with(1, Some(1));
    for harness in &mut room.desk.harnesses {
        harness.images = false;
    }
    room.desk.equip(ThreadId(1));
    room
}

fn dropped(room: &mut Room, files: Vec<std::path::PathBuf>) {
    let moved = Moved::Dropped { files, x: 3, y: 4 };
    room.desk.take(Note::Dragged {
        window: MAIN,
        moved,
    });
    let window = room.desk.window(MAIN).expect("the window");
    let drag = room.desk.composing_of(window).drag.expect("a drag");
    assert!(drag.is_dropped);
    room.acts_quietly(BoxAct::TakeDrop { drag: drag.number });
}

#[test]
fn a_picture_stays_with_its_thread_over_a_switch_and_a_restart() {
    let mut room = Room::with(2, Some(1));
    let picture = room.has_picture(1);
    let shown = room.message_box();
    assert_eq!((shown.settled, shown.is_adding), (1, false));
    let address = &shown.images[0].address;
    assert!(address.starts_with("picture/") && address.ends_with(&picture.0));
    room.goes_to(2);
    assert!(room.images().is_empty());
    room.goes_to(1);
    assert_eq!(room.images(), std::slice::from_ref(&picture.0));

    let mut room = room.quits();
    assert_eq!(room.images(), std::slice::from_ref(&picture.0));
    assert!(room.image_file(&picture.0).exists());
    room.acts(BoxAct::RemoveImage {
        name: picture.0.clone(),
    });
    assert!(room.images().is_empty());
    assert!(room.desk.store.conversations().flush(super::LONGEST_WAIT));
    assert!(!room.image_file(&picture.0).exists());
}

#[test]
fn a_message_and_its_picture_are_in_the_database_before_the_agent_gets_them() {
    let mut room = Room::with(1, Some(1));
    let picture = room.has_picture(1);
    room.says("look");
    let conversations = room.desk.store.conversations().clone();
    let (commands, file) = (room.commands.clone(), room.image_file(&picture.0));
    let work = room.scratch.file("project");
    let agent = std::thread::spawn(move || {
        loop {
            let command = commands.recv_timeout(super::LONGEST_WAIT);
            if let Command::Prompt { images, .. } = command.expect("a prompt") {
                assert_eq!(images, std::slice::from_ref(&file));
                let reading = conversations.read(ThreadId(1), "fake", &work);
                let kept = reading.recv_timeout(super::LONGEST_WAIT);
                return (kept.expect("an answer").expect("it"), file.exists());
            }
        }
    });
    room.opens(1);
    let (kept, has_picture) = agent.join().expect("the agent's side");
    let Some(Content::Text(sent)) = kept.entries.first().map(|entry| &entry.content) else {
        panic!("the message is not in the database");
    };
    assert_eq!((&*sent.text, &sent.files), ("look", &vec![picture]));
    assert!(has_picture);
}

#[test]
fn what_is_not_a_picture_or_one_too_many_is_refused_with_a_sentence() {
    let mut room = Room::with(1, Some(1));
    room.announces(1);
    room.uploads(1, b"no picture".to_vec());
    room.adds();
    let problem = room.message_box().problem;
    let expected = "This file is not an image Fake agent takes.";
    assert_eq!(problem.as_deref(), Some(expected));

    for number in 2..=21 {
        room.has_picture(number);
    }
    assert_eq!(room.message_box().problem, None);
    room.announces(22);
    room.uploads(22, png());
    room.adds();
    let shown = room.message_box();
    assert_eq!((shown.images.len(), shown.settled), (20, 22));
    let expected = "A message takes 20 images at most.";
    assert_eq!(shown.problem.as_deref(), Some(expected));
}

#[test]
fn an_agent_that_takes_no_pictures_says_so_and_nothing_is_lost() {
    let mut room = Room::with(1, Some(1));
    let picture = room.has_picture(1);
    room.has_picture(2);
    for harness in &mut room.desk.harnesses {
        harness.images = false;
    }
    room.desk.equip(ThreadId(1));
    let shown = room.message_box();
    let expected = "Fake agent does not take images. Remove them, or pick another agent.";
    assert_eq!(shown.refusal.as_deref(), Some(expected));
    assert!(!shown.can_send);
    room.says("look");
    assert_eq!(room.composed().1, "look");
    assert_eq!(room.images().len(), 2);
    assert_eq!(room.images()[0], picture.0);

    let mut room = text_only();
    room.announces(1);
    room.uploads(1, png());
    room.adds();
    let problem = room.message_box().problem;
    assert_eq!(problem.as_deref(), Some("Fake agent does not take images."));
}

#[test]
fn a_queued_picture_that_is_not_taken_any_more_holds_the_queue() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    room.has_picture(1);
    room.says("look");
    for harness in &mut room.desk.harnesses {
        harness.images = false;
    }
    room.desk.equip(ThreadId(1));
    room.hears(1, crate::desk::tests::support::ended());
    assert!(prompts(&room.to_agents()).is_empty());
    let queue = room.message_box().queue;
    let expected = "Fake agent does not take images. Remove the message, or pick another agent.";
    assert_eq!(queue.refusal.as_deref(), Some(expected));
    assert!(queue.is_held && !queue.can_send_next);
    let key = queue.messages[0].key;
    room.acts(BoxAct::SteerNow { key });
    assert_eq!(room.queued(), ["look"]);
}

#[test]
fn a_drop_attaches_pictures_and_mentions_the_other_files() {
    let mut room = Room::with(1, Some(1));
    let picture = room.has_file("a.png", &png());
    let text = room.has_file("my notes.txt", b"notes");
    let outside = room.scratch.file("звіт.txt");
    fs::write(&outside, "far").expect("a file");
    dropped(&mut room, vec![picture, text, outside.clone()]);
    room.adds();
    assert_eq!(room.images().len(), 1);
    let inserts = room.message_box().inserts;
    let expected = format!("@\"my notes.txt\" @{}", outside.display());
    assert_eq!(inserts[0].text, expected);

    let window = room.desk.window(MAIN).expect("the window");
    assert!(room.desk.composing_of(window).drag.is_none());
}

#[test]
fn a_drag_that_leaves_is_gone_and_one_that_was_not_dropped_gives_no_file() {
    let mut room = Room::with(1, Some(1));
    let file = room.has_file("a.txt", b"a");
    let over = |files, x| Note::Dragged {
        window: MAIN,
        moved: Moved::Over { files, x, y: 1 },
    };
    room.desk.take(over(Some(vec![file]), 1));
    let drag = |room: &Room| {
        let window = room.desk.window(WindowName::Main).expect("the window");
        room.desk.composing_of(window).drag
    };
    let first = drag(&room).expect("a drag");
    room.desk.take(over(None, 9));
    let moved = drag(&room).expect("a drag");
    assert_eq!((moved.number, moved.x), (first.number, 9));
    room.acts(BoxAct::TakeDrop { drag: first.number });
    assert!(!room.talk().is_adding());
    room.note(Note::Dragged {
        window: MAIN,
        moved: Moved::Left,
    });
    assert!(drag(&room).is_none());
}

#[test]
fn a_picture_alone_starts_the_agent_and_is_a_message() {
    let mut room = Room::with(1, Some(1));
    room.has_picture(1);
    room.pump();
    let told = room.to_agents();
    assert!(told.iter().any(|c| matches!(c, Command::Create { .. })));
    room.does(Intent::Send(room.typed_in(1, "")));
    room.opens(1);
    let told = room.to_agents();
    let sent = |c: &Command| matches!(c, Command::Prompt { images, .. } if images.len() == 1);
    assert!(told.iter().any(sent));
}
