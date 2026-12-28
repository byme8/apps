use super::support::{folders, prompts};
use crate::desk::Note;
use crate::desk::tests::{MAIN, Room};
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::thread::ThreadId;
use crate::thread::opening::Picked;

fn drafting(text: &str) -> (Room, u64) {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    room.does(Intent::Typed(room.typed_in(draft, text)));
    (room, draft)
}

fn knows(room: &Room, folder: &std::path::Path) -> bool {
    let saved = room.desk.store.saved();
    saved.known_folders().contains(&folder)
}

#[test]
fn a_moved_draft_keeps_text_and_picture_and_starts_in_the_new_folder() {
    let (mut room, draft) = drafting("keep me");
    let picture = room.has_picture(1);
    room.opens(draft);
    let project = room.scratch.file("project");
    assert_eq!(folders(&room.to_agents()), [project]);

    let other = room.scratch.file("other");
    let folder = Some(other.display().to_string());
    room.acts(BoxAct::MoveDraft { folder });
    assert_eq!(room.composed().1, "keep me");
    assert_eq!(room.images(), [picture.0]);
    assert_eq!(room.closed(), [draft]);
    room.has_ended(draft);
    assert_eq!(folders(&room.to_agents()), std::slice::from_ref(&other));
    let record = room.record(draft).expect("the draft");
    assert_eq!((&record.folder, &record.session), (&other, &None));

    room.says("keep me");
    room.opens(draft);
    assert_eq!(prompts(&room.to_agents()), ["keep me"]);
}

#[test]
fn a_chosen_folder_is_for_the_draft_that_asked() {
    let (mut room, draft) = drafting("keep me");
    room.acts(BoxAct::MoveDraft { folder: None });
    let chosen = room.scratch.file("chosen");
    assert_eq!(room.record(draft).expect("the draft").folder, chosen);
    assert_eq!(
        (room.thread(), room.composed().1),
        (draft, "keep me".into())
    );
    assert!(knows(&room, &chosen));
}

#[test]
fn a_folder_chosen_for_a_draft_that_was_started_or_is_gone_only_goes_into_the_sidebar() {
    let chosen = |room: &mut Room| {
        let folder = Some(room.scratch.file("chosen"));
        let window = MAIN;
        room.note(Note::FolderChosen { window, folder });
    };
    let (mut room, draft) = drafting("go");
    room.acts_quietly(BoxAct::MoveDraft { folder: None });
    room.notes.drain().for_each(drop);
    room.starts_turn("go");
    chosen(&mut room);
    let project = room.scratch.file("project");
    assert_eq!(room.record(draft).expect("the thread").folder, project);
    assert_eq!(room.thread(), draft);
    assert!(knows(&room, &room.scratch.file("chosen")));

    let (mut room, draft) = drafting("");
    room.acts_quietly(BoxAct::MoveDraft { folder: None });
    room.notes.drain().for_each(drop);
    room.goes_to(1);
    assert!(room.record(draft).is_none());
    chosen(&mut room);
    assert_eq!(room.thread(), 1);
    assert!(knows(&room, &room.scratch.file("chosen")));
}

#[test]
fn a_second_request_for_a_folder_is_dropped_while_the_first_is_open() {
    let (mut room, _) = drafting("");
    room.hears_host();
    room.acts_quietly(BoxAct::MoveDraft { folder: None });
    room.acts_quietly(BoxAct::MoveDraft { folder: None });
    assert_eq!(room.hears_host(), ["choose_folder"]);
}

#[test]
fn a_thread_that_is_started_over_keeps_what_was_not_sent_and_starts_a_new_agent() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    room.says("queued");
    let picture = room.has_picture(1);
    room.does(Intent::Typed(room.typed_in(1, "typed")));
    room.to_agents();
    room.desk
        .with_thread(ThreadId(1), |talk| talk.start_over(Picked::default()));
    room.desk.settle();
    let told = room.to_agents();
    assert!(told.iter().any(|c| matches!(c, Command::Close { .. })));
    assert_eq!(room.queued(), ["queued"]);
    assert_eq!(room.composed().1, "typed");
    assert_eq!(room.images(), [picture.0]);
}
