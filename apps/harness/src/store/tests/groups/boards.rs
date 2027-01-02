use std::path::{Path, PathBuf};

use super::record;
use crate::store::boards::{BoardKey, Boards, GroupBy};
use crate::store::record::Saved;

fn folder(name: &str) -> BoardKey {
    BoardKey::Folder(PathBuf::from(name))
}

fn names(boards: &Boards) -> Vec<String> {
    let named = |key: &BoardKey| match key {
        BoardKey::Folder(folder) => folder.display().to_string(),
        BoardKey::Group(group) => group.0.to_string(),
        BoardKey::NoGroup => String::new(),
    };
    boards.order.iter().map(named).collect()
}

#[test]
fn a_board_lands_on_the_place_of_its_target_in_both_directions() {
    for (moved, target, wanted) in [
        ("a", "c", ["b", "c", "a", "d"]),
        ("d", "b", ["a", "d", "b", "c"]),
        ("b", "b", ["a", "b", "c", "d"]),
        ("b", "gone", ["a", "b", "c", "d"]),
    ] {
        let mut boards = Boards {
            order: ["a", "b", "c", "d"].map(folder).to_vec(),
            ..Boards::default()
        };
        boards.put_at(&folder(moved), &folder(target));
        assert_eq!(names(&boards), wanted, "{moved} on {target}");
    }
}

#[test]
fn folding_twice_is_kept_once() {
    let mut boards = Boards::default();
    boards.fold(&folder("a"), true);
    boards.fold(&folder("a"), true);
    assert_eq!(boards.folded, [folder("a")]);
    boards.fold(&folder("a"), false);
    assert!(!boards.is_folded(&folder("a")) && boards.folded.is_empty());
}

#[test]
fn a_removed_folder_or_group_leaves_the_order_and_the_folded_ones() {
    let mut saved = Saved::default();
    let (gone, stays) = ("Gone".to_string(), "Stays".to_string());
    let (gone, stays) = (saved.add_group(gone), saved.add_group(stays));
    saved.threads.push(record(1, "/work/used"));
    let keys = vec![
        BoardKey::Group(gone),
        folder("/work/empty"),
        BoardKey::NoGroup,
        folder("/work/used"),
        BoardKey::Group(stays),
    ];
    saved.boards = Boards {
        group_by: GroupBy::Group,
        order: keys.clone(),
        folded: keys,
    };

    saved.delete_group(gone);
    saved.remove_folder(Path::new("/work/empty"));
    saved.remove_folder(Path::new("/work/used"));

    let left = [
        BoardKey::NoGroup,
        folder("/work/used"),
        BoardKey::Group(stays),
    ];
    assert_eq!(saved.boards.order, left);
    assert_eq!(saved.boards.folded, left);
}
