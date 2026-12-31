use super::{listed, listed_with, path, thread, two_folders};
use crate::link::threads::{ListEntry, ListItem, Mark};
use crate::list::model;
use crate::store::tree::Place;
use crate::thread::ThreadId;

const EACH: [(model::Mark, Mark, bool); 7] = [
    (model::Mark::None, Mark::None, false),
    (model::Mark::Finished, Mark::Finished, false),
    (model::Mark::Working, Mark::Working, true),
    (model::Mark::Held, Mark::Held, false),
    (model::Mark::Failed, Mark::Failed, false),
    (model::Mark::Asking, Mark::Asking, true),
    (model::Mark::Waiting, Mark::Waiting, true),
];

fn section_mark(entry: &ListEntry) -> Mark {
    match &entry.item {
        ListItem::Section { mark, .. } => *mark,
        ListItem::Group(group) => group.mark,
        ListItem::Thread(_) | ListItem::Run(_) => panic!("a section"),
    }
}

fn marks(thread: ThreadId) -> model::Mark {
    match thread.0 {
        1 => model::Mark::Waiting,
        3 => model::Mark::Working,
        _ => model::Mark::None,
    }
}

#[test]
fn each_mark_reaches_its_row_and_a_running_agent_asks_before_removal() {
    let saved = two_folders();

    for (mark, shown, asks) in EACH {
        let list = listed_with(&saved, &|_| mark);
        let row = thread(&list, 1);
        assert_eq!((row.mark, row.asks_before_removal), (shown, asks));
    }
}

#[test]
fn a_thread_not_seen_since_its_end_is_finished_unless_more_is_to_say() {
    let mut saved = two_folders();
    saved.threads[0].unseen = true;
    saved.threads[2].unseen = true;

    let list = listed_with(&saved, &marks);
    assert_eq!(thread(&list, 1).mark, Mark::Waiting);
    assert_eq!(thread(&listed(&saved), 1).mark, Mark::Finished);

    saved.threads[0].unseen = false;
    assert_eq!(thread(&listed(&saved), 1).mark, Mark::None);
}

#[test]
fn only_a_closed_folder_shows_the_strongest_mark_of_its_threads() {
    let mut saved = two_folders();
    assert_eq!(section_mark(&listed_with(&saved, &marks)[0]), Mark::None);

    saved.collapsed_folders = vec![path("/work/a")];
    assert_eq!(section_mark(&listed_with(&saved, &marks)[0]), Mark::Waiting);
}

#[test]
fn a_folded_thread_shows_the_strongest_mark_of_what_it_hides() {
    let mut saved = two_folders();
    let placed = saved.place(ThreadId(1), Place::Under(ThreadId(3)));
    placed.expect("a place under the third thread");
    let list = listed_with(&saved, &marks);
    assert_eq!(thread(&list, 3).mark, Mark::Working);
    assert_eq!(thread(&list, 1).mark, Mark::Waiting);

    saved.threads[2].folded = true;

    let list = listed_with(&saved, &marks);
    assert_eq!(super::keys(&list), ["f:/work/a", "t:3", "f:/work/b", "t:2"]);
    assert_eq!(thread(&list, 3).mark, Mark::Waiting);
}
