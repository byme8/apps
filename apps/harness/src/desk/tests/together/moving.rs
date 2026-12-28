use crate::desk::tests::{MAIN, Room};
use crate::link::around::together::{Place, Reach};
use crate::link::intent::Intent;
use crate::link::threads::{Dialog, Head};
use crate::thread::ThreadId;

impl Room {
    fn moves(&mut self, thread: u64, place: Place) {
        self.does(Intent::Move { thread, place });
    }

    fn weighs(&mut self, thread: u64) -> Option<Reach> {
        let thread = Some(thread);
        self.does(Intent::Weigh { thread });
        self.reach()
    }

    fn reach(&mut self) -> Option<Reach> {
        self.desk.refresh_list();
        let window = self.desk.window(MAIN).expect("the window");
        self.desk.together_of(window).reach
    }

    fn head(&mut self) -> Head {
        self.desk.refresh_list();
        let window = self.desk.window(MAIN).expect("the window");
        window.head.clone().expect("a head")
    }
}

#[test]
fn a_thread_takes_everything_below_it_along() {
    let mut room = Room::made(4, |saved| {
        super::put_below(saved, 1, [2]);
        super::grouped(saved, "Release", &[4]);
    });
    room.moves(1, Place::Under { thread: 4 });
    assert_eq!((room.parent(1), room.parent(2)), (Some(4), Some(1)));
    assert_eq!(room.group(2), room.group(4));

    room.moves(1, Place::Group { group: 5 });
    assert_eq!((room.parent(1), room.group(2)), (None, Some(5)));
    room.moves(1, Place::Folder);
    assert_eq!((room.parent(2), room.group(2)), (Some(1), None));
}

#[test]
fn an_impossible_place_is_dropped() {
    let mut room = Room::made(4, |saved| {
        super::put_below(saved, 1, [2]);
        super::put_below(saved, 2, [3]);
    });
    let version = room.desk.store.version();
    for (thread, parent) in [(1, 1), (1, 3), (2, 1), (4, 9), (9, 1)] {
        room.moves(thread, Place::Under { thread: parent });
    }
    room.moves(4, Place::Folder);
    room.moves(4, Place::Group { group: 9 });
    assert_eq!(room.desk.store.version(), version);
}

#[test]
fn what_is_offered_leaves_out_the_thread_its_parent_and_those_below() {
    let mut room = Room::made(5, |saved| {
        super::put_below(saved, 1, [2]);
        super::put_below(saved, 2, [3]);
        super::grouped(saved, "Release", &[5]);
        super::grouped(saved, "Empty", &[]);
    });
    let project = room.scratch.file("project").display().to_string();
    let reach = room.weighs(2).expect("a reach");
    assert_eq!((reach.thread, reach.under), (2, vec![5, 4]));
    let takes: Vec<_> = reach.groups.iter().map(|group| group.takes).collect();
    assert_eq!(takes, [true, true]);
    assert_eq!(reach.folder.as_deref(), Some(project.as_str()));

    let reach = room.weighs(5).expect("a reach");
    let takes: Vec<_> = reach.groups.iter().map(|group| group.takes).collect();
    assert_eq!(takes, [false, true]);
    assert!(room.weighs(4).expect("a reach").folder.is_none());
    room.does(Intent::Weigh { thread: None });
    assert_eq!(room.reach(), None);
}

#[test]
fn a_reach_follows_the_list_while_it_is_asked_for() {
    let mut room = Room::with(3, Some(1));
    assert_eq!(room.weighs(1).expect("a reach").under, [3, 2]);
    room.does(Intent::Remove { thread: 3 });
    assert_eq!(room.reach().expect("a reach").under, [2]);
    room.does(Intent::Remove { thread: 1 });
    assert_eq!(room.reach(), None);
}

#[test]
fn folded_threads_and_closed_groups_can_be_gone_under() {
    let mut room = Room::made(4, |saved| {
        super::put_below(saved, 1, [2]);
        super::grouped(saved, "Release", &[3]);
        saved.groups[0].collapsed = true;
        saved.threads[0].folded = true;
    });
    assert_eq!(room.threads(), [4, 1]);
    assert_eq!(room.weighs(4).expect("a reach").under, [3, 1, 2]);
}

#[test]
fn an_open_thread_that_the_filter_hides_can_be_moved_among_all() {
    let mut room = Room::made(3, |saved| {
        saved.threads[0].folder = "/elsewhere".into();
        saved.folder_filter = vec![saved.threads[1].folder.clone()];
    });
    assert_eq!(room.threads(), [3, 2]);
    assert_eq!(room.weighs(1).expect("a reach").under, [3, 2]);
    assert_eq!(room.weighs(2).expect("a reach").under, [3]);
    room.moves(1, Place::Under { thread: 3 });
    assert_eq!(room.parent(1), Some(3));
}

#[test]
fn a_parent_is_chosen_in_a_dialog_and_checked_again() {
    let mut room = Room::made(4, |saved| super::put_below(saved, 1, [2]));
    room.does(Intent::AskParent { thread: 1 });
    let Some(Dialog::Parents { number, offered }) = room.dialog().cloned() else {
        panic!("the parents");
    };
    let titles: Vec<_> = offered.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, ["Thread 4", "Thread 3"]);
    assert_eq!(offered[0].section, "project");
    room.desk.remove(&[ThreadId(4)]);
    let dialog = number;
    room.does(Intent::Choose { dialog, parent: 4 });
    assert!(room.dialog().is_none() && room.parent(1).is_none());

    room.does(Intent::AskParent { thread: 1 });
    room.does(Intent::Choose { dialog, parent: 3 });
    assert!(room.parent(1).is_none());
    let dialog = room.number();
    room.does(Intent::Choose { dialog, parent: 3 });
    assert_eq!(room.parent(1), Some(3));
}

#[test]
fn a_thread_that_can_go_nowhere_is_not_asked_about() {
    let mut room = Room::made(2, |saved| super::put_below(saved, 1, [2]));
    room.does(Intent::AskParent { thread: 1 });
    room.does(Intent::AskParent { thread: 2 });
    assert!(room.dialog().is_none());
}

#[test]
fn a_fold_is_kept_and_opening_a_thread_below_ends_it() {
    let mut room = Room::made(3, |saved| super::put_below(saved, 1, [2]));
    let (thread, is_folded) = (1, true);
    room.does(Intent::FoldThread { thread, is_folded });
    assert_eq!(room.threads(), [3, 1]);
    let head = room.head();
    assert!(head.placed.is_folded && head.asks_before_removal);
    let mut room = room.restart();
    assert_eq!(room.threads(), [3, 1]);
    room.goes_to(2);
    assert_eq!(room.threads(), [3, 1, 2]);
    assert_eq!(room.head().placed.parent, Some(1));
}
