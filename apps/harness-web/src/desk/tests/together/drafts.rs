use crate::desk::tests::{MAIN, Room};
use crate::link::intent::Intent;

impl Room {
    fn place(&mut self) -> Option<String> {
        self.desk.refresh_list();
        let window = self.desk.window(MAIN).expect("the window");
        window.head.as_ref().and_then(|head| head.place.clone())
    }
}

#[test]
fn a_draft_starts_under_a_thread_and_says_so() {
    let mut room = Room::made(2, |saved| {
        saved.threads[1].folder = "/work/other".into();
        saved.threads[1].folded = true;
        saved.collapsed_folders = vec!["/work/other".into(), saved.threads[0].folder.clone()];
    });
    room.does(Intent::NewUnder { thread: 2 });
    let draft = room.thread();
    let record = room.record(draft).expect("the draft");
    assert_eq!(record.folder.display().to_string(), "/work/other");
    assert_eq!(room.parent(draft), Some(2));
    assert_eq!(
        room.place().as_deref(),
        Some("Under \u{201C}Thread 2\u{201D}")
    );
    assert_eq!(room.threads(), [2, draft]);
    let shut = &room.desk.store.saved().collapsed_folders;
    assert_eq!(shut, &[room.scratch.file("project")]);
}

#[test]
fn a_blank_draft_that_fits_is_moved_and_no_second_one_is_made() {
    let mut room = Room::made(2, |saved| {
        super::grouped(saved, "Release", &[2]);
        saved.groups[0].collapsed = true;
    });
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    assert_eq!(room.place(), None);
    room.does(Intent::NewIn { group: 3 });
    assert_eq!(room.thread(), draft);
    assert_eq!(room.place().as_deref(), Some("In \u{201C}Release\u{201D}"));
    assert!(room.threads().contains(&draft));
    room.does(Intent::NewUnder { thread: 1 });
    assert_eq!((room.thread(), room.parent(draft)), (draft, Some(1)));
    room.does(Intent::New { folder: None });
    assert_eq!((room.thread(), room.parent(draft)), (draft, None));
}

#[test]
fn a_draft_in_an_empty_group_takes_the_folder_of_the_open_thread() {
    let mut room = Room::made(2, |saved| {
        saved.threads[1].folder = "/work/other".into();
        super::grouped(saved, "Empty", &[]);
    });
    room.does(Intent::NewIn { group: 3 });
    let draft = room.thread();
    let project = room.scratch.file("project");
    assert_eq!(room.record(draft).expect("the draft").folder, project);
    assert_eq!(room.group(draft), Some(3));
}

#[test]
fn a_folder_that_is_chosen_for_a_group_keeps_the_place_and_only_once() {
    let mut room = Room::made(0, |saved| {
        saved.open = None;
        super::grouped(saved, "Release", &[]);
    });
    room.does(Intent::NewIn { group: 1 });
    assert_eq!(room.hears_host(), ["choose_folder"]);
    let draft = room.thread();
    assert_eq!(room.group(draft), Some(1));
    room.does(Intent::Typed(room.typed_in(draft, "idea")));
    room.does(Intent::AddFolder);
    assert_ne!(room.thread(), draft);
    assert_eq!(room.group(room.thread()), None);
}

#[test]
fn a_parent_that_is_removed_before_the_draft_is_made_leaves_it_on_the_top_level() {
    let mut room = Room::with(2, Some(1));
    let batches = room.subscribes();
    room.intend(Intent::NewUnder { thread: 2 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.intend(Intent::Remove { thread: 2 });
    room.answers_flush(&shown, None);
    let draft = room.thread();
    assert_eq!((room.parent(draft), room.place()), (None, None));
}

#[test]
fn a_draft_and_a_missing_thread_or_group_take_no_new_thread() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    room.does(Intent::NewUnder { thread: draft });
    room.does(Intent::NewUnder { thread: 99 });
    room.does(Intent::NewIn { group: 99 });
    assert_eq!((room.thread(), room.parent(draft)), (draft, None));
}
