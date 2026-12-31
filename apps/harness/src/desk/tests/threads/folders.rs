use crate::desk::Note;
use crate::desk::tests::{MAIN, Room};
use crate::link::intent::{AtFolder, FolderAct, Intent};
use crate::link::threads::{ListItem, Mark};

#[test]
fn a_chosen_folder_joins_the_sidebar_and_gets_a_draft_after_the_text_is_safe() {
    let mut room = Room::with(1, Some(1));
    let batches = room.subscribes();
    room.does(Intent::AddFolder);
    assert_eq!(room.hears_host(), ["choose_folder"]);
    assert_eq!(room.open(), Some(1));
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, Some(room.typed_in(1, "typed under the dialog")));
    let draft = room.thread();
    let chosen = room.scratch.file("chosen");
    assert_eq!(room.record(draft).expect("a draft").folder, chosen);
    assert_eq!(room.kept_text(1), "typed under the dialog");
    room.goes_to(1);
    let again: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&again, None);
    room.desk.show();
    let folder = chosen.display().to_string();
    let listed = |room: &Room| {
        let mut folders = room.desk.listing.folders.iter();
        folders
            .find(|listed| listed.path == folder)
            .map(|f| f.is_removable)
    };
    assert_eq!(listed(&room), Some(true));
    let folder = folder.clone();
    room.does(Intent::Folder(AtFolder {
        folder,
        act: FolderAct::Remove,
    }));
    room.desk.show();
    assert_eq!(listed(&room), None);
}

#[test]
fn no_chosen_folder_changes_nothing() {
    let mut room = Room::with(1, Some(1));
    let (window, folder) = (MAIN, None);
    room.note(Note::FolderChosen { window, folder });
    assert_eq!(room.open(), Some(1));
    assert_eq!(room.desk.store.saved().threads.len(), 1);
}

#[test]
fn a_new_thread_without_any_folder_asks_for_one() {
    let mut room = Room::with(0, None);
    room.does(Intent::New { folder: None });
    assert_eq!(room.hears_host(), ["choose_folder"]);
    let chosen = room.scratch.file("chosen");
    let draft = room.thread();
    assert_eq!(room.record(draft).expect("a draft").folder, chosen);
}

#[test]
fn a_folded_section_shows_the_mark_of_its_threads_and_a_new_draft_opens_it() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    let section = format!("f:{}", room.scratch.file("project").display());
    room.does(Intent::Toggle {
        section: section.clone(),
    });
    room.desk.show();
    let [only] = &room.desk.listing.items[..] else {
        panic!("one row");
    };
    assert_eq!(only.key, section);
    assert!(matches!(
        &only.item,
        ListItem::Section {
            mark: Mark::Working,
            is_collapsed: true,
            ..
        }
    ));
    room.does(Intent::New { folder: None });
    room.desk.show();
    assert_eq!(room.desk.listing.items.len(), 4);
}

#[test]
fn the_filter_shows_only_its_folders_and_a_session_id_is_copied() {
    let mut room = Room::with(1, Some(1));
    room.desk.store.edit(crate::thread::ThreadId(1), |r| {
        r.session = Some("s-1".into())
    });
    room.does(Intent::CopySession { thread: 1 });
    room.does(Intent::Paste);
    assert_eq!(room.hears_host(), ["copy s-1", "paste"]);
    let other = room.scratch.file("other").display().to_string();
    room.does(Intent::New {
        folder: Some(other.clone()),
    });
    let folders = vec![other];
    room.does(Intent::Filter { folders });
    room.desk.show();
    assert_eq!(room.desk.listing.items.len(), 2);
    room.does(Intent::Filter {
        folders: Vec::new(),
    });
    room.desk.show();
    assert_eq!(room.desk.listing.items.len(), 4);
}
