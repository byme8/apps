use super::{listed_with, thread, two_folders};
use crate::list::model::Mark;
use crate::list::search::found;
use crate::list::settled::settled_section;
use crate::list::{items, tree};
use crate::store::record::{GroupId, Saved};
use crate::store::tests::support::record;
use crate::store::tree::Place;
use crate::thread::ThreadId;

fn chain() -> Saved {
    let mut saved = two_folders();
    saved.threads.extend([4, 5].map(|id| record(id, "/work/a")));
    let group = saved.add_group("Release".to_string());
    saved.move_thread(ThreadId(1), Some(group));
    for (thread, parent) in [(2, 1), (3, 2), (4, 1)] {
        let placed = saved.place(ThreadId(thread), Place::Under(ThreadId(parent)));
        placed.expect("a place");
    }
    saved
}

#[test]
fn a_row_knows_its_place_and_what_can_be_settled_below_it() {
    let saved = chain();
    let working = |thread: ThreadId| match thread.0 {
        3 | 4 => Mark::Working,
        _ => Mark::None,
    };
    let list = listed_with(&saved, &working);
    let places: Vec<_> = [1, 2, 3, 4]
        .iter()
        .map(|id| {
            let placed = &thread(&list, *id).placed;
            (
                placed.parent,
                placed.below,
                placed.asks_to_settle,
                placed.can_settle,
            )
        })
        .collect();
    let expected = [
        (None, 3, true, true),
        (Some(1), 1, false, true),
        (Some(2), 0, false, false),
        (Some(1), 0, false, false),
    ];
    assert_eq!(places, expected);
    assert_eq!(thread(&list, 3).placed.group, Some(4));
    assert_eq!(thread(&list, 5).placed.group, None);
}

#[test]
fn every_thread_belongs_to_the_group_of_its_root() {
    let saved = chain();
    let groups = tree::groups_of(&saved);
    for record in &saved.threads {
        let own = saved.group_of(record.id).map(|group| group.id);
        assert_eq!(groups.get(&record.id).copied(), own);
    }
    assert_eq!(groups.get(&ThreadId(3)), Some(&GroupId(4)));
}

#[test]
fn a_settled_thread_names_its_folder_and_group_and_stands_flat() {
    let mut saved = chain();
    saved.settle(&[ThreadId(3), ThreadId(1), ThreadId(5)]);
    let settled = settled_section(&saved, &[], &|_| Mark::None);
    let list = items::items(&settled, &saved.groups, &items::Runs::new());
    let keys: Vec<_> = list.iter().map(|entry| entry.key.as_str()).collect();
    assert_eq!(keys, ["t:5", "t:3", "t:1"]);
    let row = thread(&list, 3);
    assert_eq!(row.group_name.as_deref(), Some("Release"));
    assert_eq!((row.folder.as_deref(), row.level), (Some("a"), 0));
    assert!(row.placed.is_settled && !row.placed.can_settle);
    let found = found(&settled, "release");
    assert_eq!(found[0].rows.len(), 2);
}
