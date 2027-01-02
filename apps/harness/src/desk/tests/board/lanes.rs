use std::path::PathBuf;

use super::{BoardAct, Room};
use crate::desk::tests::support::saved;
use crate::link::around::board::{BoardBy, BoardPlace, BoardStep};
use crate::link::intent::Intent;
use crate::store::record::Saved;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

const FAKE: [(&str, bool); 1] = [("fake", true)];

fn made(folders: &[&str], by: BoardBy, change: impl FnOnce(&mut Saved)) -> Room {
    let scratch = Scratch::new();
    let mut saved = saved(&scratch, folders.len() as u64, None);
    for (thread, folder) in saved.threads.iter_mut().zip(folders) {
        thread.folder = PathBuf::from(format!("/gone/{folder}"));
    }
    change(&mut saved);
    let mut room = Room::keeping(scratch, saved);
    room.offers_agents(&FAKE);
    room.at_board(BoardAct::Switch { is_on: true });
    room.at_board(BoardAct::GroupBy { by });
    room
}

fn step(board: &str, step: BoardStep) -> BoardAct {
    BoardAct::MoveBoard {
        board: board.to_string(),
        step,
    }
}

fn fold(board: &str) -> BoardAct {
    BoardAct::Fold {
        board: board.to_string(),
        is_folded: true,
    }
}

fn done(thread: u64) -> BoardAct {
    BoardAct::Move {
        thread,
        to: BoardPlace::Done,
    }
}

impl Room {
    fn lanes(&mut self) -> Vec<String> {
        self.cards();
        let lanes = self.desk.listing.lanes.lanes.iter();
        lanes
            .map(|lane| {
                format!(
                    "{}{}",
                    lane.name,
                    if lane.is_folded { " folded" } else { "" }
                )
            })
            .collect()
    }

    fn in_lanes(&mut self) -> Vec<(String, Vec<u64>)> {
        let cards = self.cards();
        let lanes = self.desk.listing.lanes.lanes.iter();
        lanes
            .map(|lane| {
                let own = cards.iter();
                let own = own.filter(|card| card.board.as_ref() == Some(&lane.board));
                (lane.name.clone(), own.map(|card| card.thread).collect())
            })
            .collect()
    }

    fn settled_is(&mut self, thread: u64, settled: bool) {
        if settled {
            self.does(Intent::Settle { thread });
        } else {
            self.desk.bring_back(ThreadId(thread));
        }
    }
}

#[test]
fn each_folder_is_a_board_by_name_and_every_card_is_in_one() {
    let mut room = made(&["zoo", "Apple", "mid", "zoo"], BoardBy::Project, |_| {});

    let lanes = room.in_lanes();
    let named = |name: &str, cards: &[u64]| (name.to_string(), cards.to_vec());
    assert_eq!(
        lanes,
        [
            named("Apple", &[2]),
            named("mid", &[3]),
            named("zoo", &[1, 4])
        ]
    );
    assert!(room.cards().iter().all(|card| card.folder.is_empty()));

    room.at_board(BoardAct::GroupBy { by: BoardBy::None });
    assert!(room.in_lanes().is_empty());
    let cards = room.cards();
    assert!(cards.iter().all(|card| card.board.is_none()));
    assert_eq!(cards[0].folder, "zoo");
}

#[test]
fn a_card_is_in_the_group_of_its_root_and_a_new_group_comes_last() {
    let mut room = made(&["a"; 4], BoardBy::Group, |saved| {
        let beta = saved.add_group("beta".to_string());
        let alpha = saved.add_group("Alpha".to_string());
        saved.move_thread(ThreadId(1), Some(beta));
        saved.move_thread(ThreadId(2), Some(alpha));
        saved.threads[3].parent = Some(ThreadId(1));
        saved.threads[3].task = Some(Default::default());
    });
    let named = |name: &str, cards: &[u64]| (name.to_string(), cards.to_vec());
    assert_eq!(
        room.in_lanes(),
        [
            named("Alpha", &[2]),
            named("beta", &[1, 4]),
            named("No group", &[3])
        ]
    );

    room.desk.store.change(|saved| {
        let new = saved.add_group("Aaa".to_string());
        saved.move_thread(ThreadId(2), Some(new));
    });
    assert_eq!(room.lanes(), ["beta", "No group", "Aaa"]);
}

#[test]
fn a_board_steps_over_those_that_are_not_shown_and_they_keep_their_place() {
    let mut room = made(&["a", "b", "c", "d"], BoardBy::Project, |_| {});
    assert_eq!(room.lanes(), ["a", "b", "c", "d"]);
    room.settled_is(2, true);
    assert_eq!(room.lanes(), ["a", "c", "d"]);

    room.at_board(step("p:/gone/a", BoardStep::Down));
    assert_eq!(room.lanes(), ["c", "a", "d"]);
    room.at_board(step("p:/gone/a", BoardStep::Down));
    room.at_board(step("p:/gone/a", BoardStep::Down));
    assert_eq!(room.lanes(), ["c", "d", "a"]);
    let board = "p:/gone/c".to_string();
    room.at_board(step("p:/gone/a", BoardStep::At { board }));
    room.at_board(step("p:/gone/a", BoardStep::Up));
    assert_eq!(room.lanes(), ["a", "c", "d"]);

    room.settled_is(2, false);
    assert_eq!(room.lanes()[0], "b");
    room.at_board(step("p:/gone/unknown", BoardStep::Up));
    assert_eq!(room.lanes(), ["b", "a", "c", "d"]);
}

#[test]
fn the_choice_the_order_and_what_is_folded_are_kept_over_a_restart() {
    let mut room = made(&["a", "b"], BoardBy::Project, |_| {});
    room.lanes();
    room.at_board(step("p:/gone/b", BoardStep::Up));
    room.at_board(fold("p:/gone/a"));
    let mut room = room.restart();
    room.offers_agents(&FAKE);
    assert_eq!(room.lanes(), ["b", "a folded"]);

    room.at_board(BoardAct::GroupBy { by: BoardBy::Group });
    assert_eq!(room.lanes(), ["No group"]);
    room.at_board(BoardAct::GroupBy {
        by: BoardBy::Project,
    });
    assert_eq!(room.lanes(), ["b", "a folded"]);

    room.at_board(BoardAct::Switch { is_on: false });
    room.at_board(BoardAct::GroupBy { by: BoardBy::None });
    room.at_board(BoardAct::Switch { is_on: true });
    assert_eq!(room.lanes(), ["b", "a folded"]);
}

#[test]
fn a_folded_thread_of_another_folder_is_counted_where_its_card_is() {
    let mut room = made(&["a", "b", "b"], BoardBy::Project, |saved| {
        saved.threads[1].parent = Some(ThreadId(1));
        saved.threads[2].parent = Some(ThreadId(2));
    });
    assert_eq!(room.in_lanes(), [("a".to_string(), vec![1])]);
    let below = room.card(1).below;
    let mut below: Vec<u64> = below.iter().map(|below| below.thread).collect();
    below.sort_unstable();
    assert_eq!(below, [2, 3]);
    let folded = room.desk.listing.folded.iter();
    let boards: Vec<_> = folded.filter_map(|card| card.board.as_deref()).collect();
    assert_eq!(boards, ["p:/gone/a"; 2]);

    room.desk
        .store
        .change(|saved| saved.threads[1].task = Some(Default::default()));
    let lanes = room.in_lanes();
    assert_eq!(
        lanes,
        [("a".to_string(), vec![1]), ("b".to_string(), vec![2])]
    );
    assert_eq!(room.card(2).below.len(), 1);
}

#[test]
fn after_done_the_next_of_the_same_board_opens_then_of_the_others_from_the_top() {
    let mut room = made(&["a", "a", "b", "c", "a"], BoardBy::Project, |_| {});
    room.lanes();
    room.at_board(step("p:/gone/c", BoardStep::Up));
    room.at_board(step("p:/gone/c", BoardStep::Up));
    room.at_board(fold("p:/gone/c"));
    assert_eq!(room.lanes(), ["c folded", "a", "b"]);

    room.goes_to(2);
    for (thread, next) in [(2, 5), (5, 1), (1, 4), (4, 3)] {
        room.at_board(done(thread));
        assert_eq!(room.open(), Some(next), "after {thread}");
    }
    room.at_board(done(3));
    assert_eq!(room.open(), None);
}

#[test]
fn after_settle_the_next_of_the_same_board_opens_else_the_board() {
    let mut room = made(&["a", "b", "b"], BoardBy::Project, |_| {});
    room.lanes();
    room.goes_to(3);
    for next in [Some(2), Some(1), None] {
        let thread = room.thread();
        room.does(Intent::Settle { thread });
        assert_eq!(room.open(), next, "after {thread}");
    }
}
