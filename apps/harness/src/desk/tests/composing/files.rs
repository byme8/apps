use std::fs;

use serde_json::json;

use crate::desk::Note;
use crate::desk::tests::Room;
use crate::link::compose::message_box::{BoxAct, FilesState, FoundFiles};
use crate::link::intent::Intent;

fn asks(room: &mut Room, number: u32, typed: &str) {
    let typed = typed.to_string();
    room.acts_quietly(BoxAct::SearchFiles { number, typed });
}

fn finds(room: &mut Room) -> FoundFiles {
    loop {
        let note = room.notes.recv_timeout(super::LONGEST_WAIT);
        let note = note.expect("found files");
        let is_it = matches!(note, Note::Found { .. });
        room.desk.take(note);
        if is_it {
            return room.talk().found_files().expect("an answer");
        }
    }
}

fn with_files() -> Room {
    let room = Room::with(2, Some(1));
    for name in ["my file.txt", "звіт за рік.txt", "rows.ts"] {
        room.has_file(name, b"");
    }
    room
}

#[test]
fn files_are_found_by_name_with_blanks_and_cyrillic_letters() {
    let mut room = with_files();
    asks(&mut room, 1, "my");
    let reading = room.talk().found_files().expect("an answer");
    assert_eq!((reading.number, reading.state), (1, FilesState::Reading));
    let found = finds(&mut room);
    assert_eq!((found.number, found.state), (1, FilesState::Ready));
    assert_eq!(
        (found.paths, found.is_capped),
        (vec!["my file.txt".into()], false)
    );

    asks(&mut room, 2, "звіт");
    assert_eq!(finds(&mut room).paths, ["звіт за рік.txt"]);
    asks(&mut room, 3, "nothing-like-it");
    assert!(finds(&mut room).paths.is_empty());
}

#[test]
fn an_answer_to_an_older_question_or_after_a_switch_is_dropped() {
    let mut room = with_files();
    asks(&mut room, 1, "my");
    asks(&mut room, 2, "rows");
    let found = finds(&mut room);
    assert_eq!((found.number, found.paths), (2, vec!["rows.ts".into()]));
    let thread = crate::thread::ThreadId(1);
    let late = FoundFiles {
        number: 1,
        state: FilesState::Ready,
        paths: vec!["my file.txt".to_string()],
        is_capped: false,
    };
    let found = late.clone();
    room.desk.take(Note::Found { thread, found });
    assert_eq!(room.talk().found_files().map(|found| found.number), Some(2));

    room.goes_to(2);
    room.goes_to(1);
    assert_eq!(room.talk().found_files(), None);
    let found = FoundFiles { number: 2, ..late };
    room.desk.take(Note::Found { thread, found });
    assert_eq!(room.talk().found_files(), None);
}

#[test]
fn a_draft_that_is_moved_searches_its_new_folder() {
    let mut room = with_files();
    room.does(Intent::New { folder: None });
    asks(&mut room, 1, "");
    assert_eq!(finds(&mut room).paths.len(), 3);
    let other = room.scratch.file("other");
    fs::create_dir_all(&other).expect("a folder");
    fs::write(other.join("only.txt"), "").expect("a file");
    let folder = Some(other.display().to_string());
    room.acts(BoxAct::MoveDraft { folder });
    assert_eq!(room.talk().found_files(), None);
    asks(&mut room, 2, "");
    assert_eq!(finds(&mut room).paths, ["only.txt"]);
}

#[test]
fn commands_are_shown_with_their_words_on_one_line() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "/")));
    room.opens(1);
    let commands = json!([
        { "name": "review", "description": "Reads\n  the changes", "hint": "folder" },
        { "name": "план", "description": "", "hint": null },
    ]);
    room.hears(1, json!({ "event": "commands", "data": commands }));
    let commands = room.talk().commands();
    let shown: Vec<_> = commands
        .iter()
        .map(|c| (&*c.name, &*c.description))
        .collect();
    assert_eq!(shown, [("review", "Reads the changes"), ("план", "")]);
    assert_eq!(commands[0].hint.as_deref(), Some("folder"));
    let room = room.quits();
    assert_eq!(room.talk().commands(), commands);
}
