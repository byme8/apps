use std::path::Path;

use super::{keys, listed, path, two_folders};
use crate::link::threads::Folder;
use crate::list::items::folders;
use crate::list::model::{Mark, folder_name, sections};
use crate::store::record::Saved;
use crate::store::tests::support::record;
use crate::thread::ThreadId;

fn offered(saved: &Saved) -> Vec<Folder> {
    folders(saved, &sections(saved, &[], &|_| Mark::None))
}

fn folder(path: &str, name: &str, is_chosen: bool, is_removable: bool) -> Folder {
    Folder {
        path: path.to_string(),
        name: name.to_string(),
        is_chosen,
        is_removable,
        symbols_from: None,
    }
}

#[test]
fn the_filter_shows_only_the_picked_folders_and_offers_all() {
    let mut saved = two_folders();
    saved.folder_filter = vec![path("/work/b")];

    assert_eq!(keys(&listed(&saved)), ["f:/work/b", "t:2"]);
    assert_eq!(
        offered(&saved),
        [
            folder("/work/a", "a", false, false),
            folder("/work/b", "b", true, false)
        ]
    );

    saved.folder_filter.clear();
    assert_eq!(listed(&saved).len(), 5);
}

#[test]
fn an_added_folder_without_threads_is_listed_only_when_picked_and_can_be_removed() {
    let mut saved = two_folders();
    saved.add_folder(path("/work/added"));

    assert_eq!(keys(&listed(&saved))[0], "f:/work/a");
    assert_eq!(
        offered(&saved)[0],
        folder("/work/added", "added", false, true)
    );

    saved.folder_filter = vec![path("/work/added")];
    assert_eq!(keys(&listed(&saved)), ["f:/work/added"]);
    assert!(offered(&saved)[0].is_removable);
    saved.folder_filter.clear();

    saved.threads.push(record(4, "/work/added"));
    assert!(offered(&saved).iter().all(|folder| !folder.is_removable));

    saved.threads.pop();
    saved.remove_folder(Path::new("/work/added"));
    assert_eq!(keys(&listed(&saved))[0], "f:/work/a");
}

#[test]
fn an_added_folder_whose_threads_are_in_an_own_group_can_be_removed_as_today() {
    let mut saved = two_folders();
    saved.add_folder(path("/work/b"));
    let group = saved.add_group("Release".to_string());
    saved.move_thread(ThreadId(2), Some(group));

    let offered = offered(&saved);

    assert!(offered.contains(&folder("/work/b", "b", false, true)));
}

#[test]
fn folders_of_one_name_are_told_apart_by_their_parents() {
    let mut saved = two_folders();
    saved.threads.push(record(4, "/other/a"));

    let names: Vec<String> = offered(&saved).into_iter().map(|one| one.name).collect();

    assert_eq!(names, ["other/a", "work/a", "b"]);
    assert_eq!(&*folder_name(Path::new("/other/a")), "a");
    assert_eq!(&*folder_name(Path::new("/")), "/");
}
