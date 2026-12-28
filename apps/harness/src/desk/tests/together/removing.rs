use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, flush_in};
use crate::link::intent::{Decision, Intent};
use crate::server::command::Command;
use crate::store::record::Saved;
use crate::thread::ThreadId;

impl Room {
    fn removes(&mut self, thread: u64) {
        self.does(Intent::Remove { thread });
    }

    fn left(&self) -> Vec<u64> {
        let threads = self.desk.store.saved().threads.iter();
        let mut left: Vec<u64> = threads.map(|record| record.id.0).collect();
        left.sort_unstable();
        left
    }
}

fn two_levels(saved: &mut Saved) {
    super::put_below(saved, 1, [2, 3]);
    super::put_below(saved, 2, [4]);
}

#[test]
fn a_tree_is_removed_only_with_the_word_for_each_thread() {
    let mut room = Room::made(5, two_levels);
    room.works(2);
    room.does(Intent::Typed(room.typed_in(3, "unsent")));
    room.does(Intent::Settle { thread: 4 });
    room.removes(1);
    let (_, only_this, listed) = room.asked_what();
    assert_eq!(only_this.as_deref(), Some("Remove only this one"));
    let told: Vec<_> = listed
        .iter()
        .map(|below| (below.title.as_str(), below.state.as_deref()))
        .collect();
    let expected = [
        ("Thread 2", Some("working")),
        ("Thread 4", Some("settled")),
        ("Thread 3", Some("unsent text")),
    ];
    assert_eq!(told, expected);
    let stay =
        "3 threads are below it. When you remove only this one, they stay and take its place.";
    let costs = "Removing them too stops those that work and deletes text that is not sent.";
    let erases = "What is removed is erased for good.";
    assert_eq!(room.asked().2, [stay, costs, erases]);

    room.to_agents();
    room.confirms("Remove all 4");
    assert_eq!(room.left(), [5]);
    let told = room.to_agents();
    let stops =
        |command: &Command| matches!(command, Command::Interrupt { thread } if thread.0 == 2);
    assert!(told.iter().any(stops));
}

#[test]
fn those_below_take_the_place_of_the_only_one_that_is_removed() {
    let mut room = Room::made(4, |saved| {
        two_levels(saved);
        super::grouped(saved, "Release", &[1]);
    });
    let group = room.group(1);
    assert!(group.is_some());
    room.removes(2);
    assert_eq!(room.asked_what().0, "Remove both");
    room.decides(Decision::OnlyThis);
    assert_eq!(room.left(), [1, 3, 4]);
    assert_eq!(room.parent(4), Some(1));

    room.removes(1);
    room.decides(Decision::OnlyThis);
    assert_eq!((room.parent(3), room.parent(4)), (None, None));
    assert_eq!((room.group(3), room.group(4)), (group, group));
}

#[test]
fn a_thread_below_that_starts_work_during_the_question_is_asked_about_again() {
    let mut room = Room::made(3, |saved| super::put_below(saved, 1, [2, 3]));
    room.goes_to(2);
    room.starts_turn("go");
    room.hears(2, ended());
    room.goes_to(3);
    room.removes(1);
    let working = serde_json::json!({ "event": "background", "data": { "working": true } });
    room.hears(2, working);
    room.confirms("Remove all 3");
    assert_eq!(room.left(), [1, 2, 3]);
    assert_eq!(room.asked_what().2[0].state.as_deref(), Some("working"));
    room.confirms("Remove all 3");
    assert!(room.left().is_empty());
}

#[test]
fn a_thread_that_came_below_during_the_question_is_asked_about_and_not_lost() {
    let mut room = Room::made(4, |saved| super::put_below(saved, 1, [2]));
    room.removes(1);
    room.desk
        .store
        .change(|saved| super::put_below(saved, 2, [3]));
    room.confirms("Remove both");
    assert_eq!(room.left(), [1, 2, 3, 4]);
    room.confirms("Remove all 3");
    assert_eq!(room.left(), [4]);
}

#[test]
fn a_thread_that_left_the_tree_during_the_question_stays() {
    let mut room = Room::made(3, |saved| super::put_below(saved, 1, [2, 3]));
    room.removes(1);
    room.desk
        .store
        .change(|saved| saved.move_thread(ThreadId(3), None));
    room.confirms("Remove all 3");
    assert_eq!(room.left(), [3]);
}

#[test]
fn a_silent_removal_asks_when_a_thread_came_below_it_during_the_flush() {
    let mut room = Room::with(2, Some(1));
    let batches = room.subscribes();
    room.intend(Intent::Remove { thread: 1 });
    room.desk
        .store
        .change(|saved| super::put_below(saved, 1, [2]));
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, None);
    assert_eq!(room.left(), [1, 2]);
    assert_eq!(room.asked_what().0, "Remove both");
}

#[test]
fn letters_in_an_open_thread_below_turn_the_removal_into_a_new_question() {
    let mut room = Room::made(3, |saved| super::put_below(saved, 1, [2]));
    room.goes_to(2);
    let batches = room.subscribes();
    room.removes(1);
    room.desk.show();
    batches.try_iter().for_each(drop);
    let (dialog, choice) = (room.number(), Decision::Confirm);
    room.intend(Intent::Decide { dialog, choice });
    let shown: Vec<_> = batches.try_iter().collect();
    assert!(flush_in(&shown).is_some());
    room.answers_flush(&shown, Some(room.typed_in(2, "wait")));
    assert_eq!(room.left(), [1, 2, 3]);
    assert_eq!(room.asked_what().2[0].state.as_deref(), Some("unsent text"));
}

#[test]
fn a_removal_that_would_ask_while_a_dialog_is_open_is_given_up() {
    let mut room = Room::with(2, Some(1));
    let batches = room.subscribes();
    room.intend(Intent::Remove { thread: 1 });
    let shown: Vec<_> = batches.try_iter().collect();
    room.intend(Intent::Rename { thread: 2 });
    let number = room.number();
    room.answers_flush(&shown, Some(room.typed_in(1, "wait")));
    assert_eq!(room.number(), number);
    assert_eq!(room.left(), [1, 2]);
}

#[test]
fn a_thread_that_is_gone_when_the_question_is_answered_changes_nothing() {
    let mut room = Room::made(3, |saved| super::put_below(saved, 1, [2]));
    room.removes(1);
    room.desk.remove(&[ThreadId(1)]);
    room.confirms("Remove both");
    assert_eq!(room.left(), [2, 3]);
}
