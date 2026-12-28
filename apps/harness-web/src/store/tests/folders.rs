use std::path::{Path, PathBuf};

use super::support::record;
use crate::store::record::Saved;

fn two_folders() -> Saved {
    let mut saved = Saved::starting_at(3);
    saved.threads = vec![record(1, "/work/a"), record(2, "/work/b")];
    saved
}

fn paths(folders: Vec<&Path>) -> Vec<&str> {
    let folders = folders.into_iter();
    folders.filter_map(Path::to_str).collect()
}

#[test]
fn an_added_folder_without_threads_is_known_and_listed_first() {
    // TEST_POINT: a folder the user added is offered before it has a thread
    let mut saved = two_folders();

    saved.add_folder(PathBuf::from("/work/new"));

    assert_eq!(
        paths(saved.known_folders()),
        ["/work/new", "/work/b", "/work/a"]
    );
}

#[test]
fn a_folder_added_while_the_list_is_filtered_is_shown() {
    // TEST_POINT: what the user just added must not be hidden by the filter
    let mut saved = two_folders();
    saved.folder_filter = vec![PathBuf::from("/work/a")];

    saved.add_folder(PathBuf::from("/work/new"));

    assert_eq!(paths(saved.filtered_folders()), ["/work/new", "/work/a"]);
}

#[test]
fn removing_a_folder_forgets_its_place_in_the_filter_unless_it_has_threads() {
    // TEST_POINT: a removed folder must not keep the list filtered to nothing
    let mut saved = two_folders();
    saved.add_folder(PathBuf::from("/work/new"));
    saved.folder_filter = vec![PathBuf::from("/work/new"), PathBuf::from("/work/a")];

    saved.remove_folder(Path::new("/work/new"));
    saved.remove_folder(Path::new("/work/a"));

    assert_eq!(saved.folder_filter, [PathBuf::from("/work/a")]);
}
