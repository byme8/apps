use serde_json::json;

use crate::desk::tests::Room;
use crate::desk::tests::support::{asks_permission, ended};
use crate::link::intent::{Decision, Intent};
use crate::link::threads::Mark;

impl Room {
    fn settles(&mut self, thread: u64) {
        self.does(Intent::Settle { thread });
    }
}

#[test]
fn a_thread_is_settled_only_when_its_agent_has_finished() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.settles(1);
    assert!(room.settled().is_empty() && room.dialog().is_none());

    room.hears(1, asks_permission(1));
    room.settles(1);
    assert_eq!(room.mark(1), Mark::Waiting);
    assert!(room.settled().is_empty());

    room.goes_to(2);
    let closed = json!({ "event": "permissionClosed", "data": { "request": 1 } });
    room.hears(1, closed);
    room.hears(1, ended());
    assert_eq!(room.mark(1), Mark::Finished);
    room.settles(1);
    assert_eq!(room.settled(), [1]);
    assert_eq!(room.threads(), [2]);
    assert!(!room.record(1).expect("the thread").unseen);
}

#[test]
fn settling_all_leaves_a_working_thread_in_the_list() {
    let mut room = Room::with_below(3);
    room.works(2);
    room.settles(1);
    let (_, only_this, listed) = room.asked_what();
    assert_eq!(only_this.as_deref(), Some("Settle only this one"));
    let states: Vec<_> = listed.iter().map(|below| below.state.as_deref()).collect();
    assert_eq!(states, [Some("working"), None]);
    let kept = "Settled threads are kept behind \u{201C}Settled\u{201D}. Working ones stay here.";
    let stay = "2 threads below it stay if you settle only this one.";
    assert_eq!(room.asked().2, [stay, kept]);

    room.confirms("Settle 2");
    assert_eq!(room.settled(), [1, 3]);
    assert_eq!(room.mark(2), Mark::Working);
}

#[test]
fn a_thread_that_starts_work_while_the_dialog_asks_stays() {
    let mut room = Room::with_below(3);
    room.starts_turn("go");
    room.hears(1, ended());
    room.settles(1);
    let working = json!({ "event": "background", "data": { "working": true } });
    room.hears(1, working);
    room.confirms("Settle all 3");
    assert_eq!(room.settled(), [2, 3]);
    assert_eq!(room.mark(1), Mark::Working);
}

#[test]
fn a_thread_that_finishes_while_the_dialog_asks_stays() {
    let mut room = Room::with_below(3);
    room.works(2);
    room.settles(1);
    room.hears(2, ended());
    room.confirms("Settle 2");
    assert_eq!(room.settled(), [1, 3]);
    assert_eq!(room.threads(), [2]);
}

#[test]
fn threads_that_came_or_went_while_the_dialog_asks_stay() {
    let mut room = Room::made(4, |saved| super::put_below(saved, 1, [2, 3]));
    room.settles(1);
    room.desk.store.change(|saved| {
        super::put_below(saved, 1, [4]);
        saved.move_thread(crate::thread::ThreadId(3), None);
    });
    room.confirms("Settle all 3");
    assert_eq!(room.settled(), [1, 2]);
}

#[test]
fn only_this_one_leaves_the_others_where_the_nearest_listed_one_is() {
    let mut room = Room::made(3, |saved| {
        super::put_below(saved, 1, [2]);
        super::put_below(saved, 2, [3]);
    });
    room.settles(2);
    assert_eq!(room.asked_what().0, "Settle both");
    room.decides(Decision::OnlyThis);
    assert_eq!(room.settled(), [2]);
    assert_eq!(room.parent(3), Some(2));
    assert_eq!(room.shown_under(3), Some(1));

    room.does(Intent::BringBack { thread: 2 });
    assert_eq!(room.shown_under(3), Some(2));
}

#[test]
fn a_settled_open_thread_gives_way_to_the_one_before() {
    let mut room = Room::with(3, Some(1));
    room.goes_to(3);
    room.goes_to(2);
    room.settles(2);
    assert_eq!(room.open(), Some(3));
    room.settles(3);
    room.settles(1);
    assert_eq!(room.open(), None);
    assert_eq!(room.settled(), [1, 2, 3]);
}

#[test]
fn bringing_back_brings_what_is_settled_below_too() {
    let mut room = Room::with_below(3);
    room.settles(1);
    room.confirms("Settle all 3");
    room.does(Intent::BringBack { thread: 1 });
    assert!(room.settled().is_empty());
}

#[test]
fn a_draft_and_a_settled_thread_cannot_be_settled() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    room.settles(draft);
    assert_eq!(room.open(), Some(draft));
    assert!(room.settled().is_empty());
}
