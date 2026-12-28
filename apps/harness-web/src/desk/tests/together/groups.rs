use crate::desk::tests::Room;
use crate::link::around::together::{GroupItem, GroupStep};
use crate::link::intent::{Decision, Intent};
use crate::link::threads::ListItem;

impl Room {
    fn listed_groups(&mut self) -> Vec<GroupItem> {
        self.desk.refresh_list();
        let items = self.desk.listing.items.iter();
        let groups = items.filter_map(|entry| match &entry.item {
            ListItem::Group(group) => Some(group.clone()),
            _ => None,
        });
        groups.collect()
    }

    fn group_names(&mut self) -> Vec<String> {
        let groups = self.listed_groups().into_iter();
        groups.map(|group| group.name).collect()
    }

    fn steps(&mut self, group: u64, step: GroupStep) {
        self.does(Intent::MoveGroup { group, step });
    }
}

fn three() -> Room {
    Room::made(1, |saved| {
        for name in ["One", "Two", "Three"] {
            super::grouped(saved, name, &[]);
        }
    })
}

#[test]
fn a_group_is_made_and_an_empty_or_taken_name_is_refused() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::NewGroup { with: None });
    room.names("  ");
    assert_eq!(room.problem().as_deref(), Some("Enter a name."));
    room.names(" Release ");
    assert_eq!(room.group_names(), ["Release"]);

    room.does(Intent::NewGroup { with: Some(1) });
    room.names("release");
    let taken = "There is already a group called release.";
    assert_eq!(room.problem().as_deref(), Some(taken));
    assert_eq!(room.group(1), None);
    room.names("Checkout");
    assert!(room.dialog().is_none());
    assert_eq!(room.group_names(), ["Release", "Checkout"]);
    assert_eq!(room.group(1), Some(3));
}

#[test]
fn a_new_group_ends_the_search_so_that_it_is_seen() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::Search {
        text: "nothing like it".to_string(),
    });
    assert!(room.shown().is_empty());
    room.does(Intent::NewGroup { with: None });
    room.names("Release");
    assert_eq!(room.group_names(), ["Release"]);
}

#[test]
fn a_group_is_renamed_and_may_keep_its_own_name() {
    let mut room = three();
    room.does(Intent::RenameGroup { group: 2 });
    room.names("two");
    assert!(room.problem().is_some());
    room.names("ONE");
    assert_eq!(room.group_names(), ["ONE", "Two", "Three"]);
    room.does(Intent::RenameGroup { group: 9 });
    assert!(room.dialog().is_none());
}

#[test]
fn a_group_deleted_while_its_name_is_asked_stays_deleted() {
    let mut room = three();
    room.does(Intent::RenameGroup { group: 2 });
    room.desk
        .store
        .change(|saved| saved.delete_group(crate::store::record::GroupId(2)));
    room.names("Back");
    assert_eq!(room.group_names(), ["Two", "Three"]);
}

#[test]
fn groups_are_moved_up_and_down_and_to_the_place_of_another() {
    let mut room = three();
    let ends: Vec<_> = room
        .listed_groups()
        .iter()
        .map(|group| (group.is_first, group.is_last))
        .collect();
    assert_eq!(ends, [(true, false), (false, false), (false, true)]);
    room.steps(2, GroupStep::Down);
    assert_eq!(room.group_names(), ["Two", "One", "Three"]);
    room.steps(4, GroupStep::At { group: 3 });
    assert_eq!(room.group_names(), ["Three", "Two", "One"]);
    room.steps(4, GroupStep::At { group: 2 });
    assert_eq!(room.group_names(), ["Two", "One", "Three"]);
    room.steps(3, GroupStep::Up);
    room.steps(3, GroupStep::At { group: 9 });
    assert_eq!(room.group_names(), ["Two", "One", "Three"]);
}

#[test]
fn a_group_without_notes_is_deleted_at_once_and_one_with_notes_asks() {
    let mut room = Room::made(3, |saved| {
        let group = super::grouped(saved, "Release", &[1, 2]);
        super::grouped(saved, "Empty", &[]);
        let written = saved.change_notes(group, "Ship it.", 0, None);
        written.expect("the notes");
    });
    assert!(room.listed_groups()[0].has_notes);
    room.does(Intent::DeleteGroup { group: 5 });
    assert_eq!(room.group_names(), ["Release"]);

    room.does(Intent::DeleteGroup { group: 4 });
    let (_, title, sentences) = room.asked();
    assert_eq!(title, "Delete this group?");
    let back = "Its notes are deleted. Its 2 threads stay and go back to their folders.";
    assert_eq!(sentences, [back]);
    room.decides(Decision::Cancel);
    assert_eq!(room.group(1), Some(4));
    room.does(Intent::DeleteGroup { group: 4 });
    room.confirms("Delete");
    assert!(room.listed_groups().is_empty());
    assert_eq!(room.group(1), None);
}
