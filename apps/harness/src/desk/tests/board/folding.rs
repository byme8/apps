use super::{BoardAct, BoardLabel, Room, WORKING, needs_you};
use crate::desk::tests::MAIN;
use crate::desk::tests::support::{asks_permission, ended, said, saved};
use crate::link::around::board::BoardColumn;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

fn family() -> Room {
    let scratch = Scratch::new();
    let mut saved = saved(&scratch, 4, None);
    for (thread, parent) in [(1, 0), (2, 1), (3, 2)] {
        saved.threads[thread].parent = Some(ThreadId(parent + 1));
    }
    saved.threads[3].parent = None;
    let mut room = Room::keeping(scratch, saved);
    room.offers_agents(&[("fake", true)]);
    room.at_board(BoardAct::Switch { is_on: true });
    room
}

fn shown(room: &mut Room) -> Vec<(u64, Vec<u64>)> {
    let cards = room.cards();
    let below = |card: &super::BoardCard| {
        let mut below: Vec<u64> = card.below.iter().map(|below| below.thread).collect();
        below.sort_unstable();
        below
    };
    let mut shown: Vec<_> = cards
        .iter()
        .map(|card| (card.thread, below(card)))
        .collect();
    shown.sort();
    shown
}

#[test]
fn threads_below_are_counted_on_the_nearest_card_above() {
    // TEST_POINT: R34
    let mut room = family();
    assert_eq!(shown(&mut room), [(1, vec![2, 3]), (4, vec![])]);
}

#[test]
fn a_folded_thread_has_a_card_while_it_works_or_asks() {
    // TEST_POINT: R34, the one below it moves along to its card
    let mut room = family();
    room.goes_to(2);
    room.starts_turn("go");
    assert_eq!(shown(&mut room), [(1, vec![]), (2, vec![3]), (4, vec![])]);
    assert_eq!(room.card_place(2), WORKING);

    room.hears(2, asks_permission(1));
    assert_eq!(room.card_place(2), needs_you(BoardLabel::Permission));
    assert_eq!(shown(&mut room).len(), 3);
}

#[test]
fn a_folded_thread_is_folded_again_when_its_turn_has_ended() {
    let mut room = family();
    room.turn_says(2, "Found it.");
    assert_eq!(shown(&mut room), [(1, vec![2, 3]), (4, vec![])]);
}

#[test]
fn a_folded_thread_is_sorted_and_has_a_card_only_when_it_needs_the_user() {
    // TEST_POINT: R34 and stage step 12, while it is being sorted it stays folded
    for (place, has_card) in [("check", false), ("parked", false), ("decide", true)] {
        let mut room = family();
        room.offers_small();
        room.goes_to(2);
        room.starts_turn("go");
        room.hears(2, said("What now?"));
        room.hears(2, ended());
        room.at_board(BoardAct::ShowBoard);
        let asked = room.asks_small();
        assert_eq!(asked.thread, 2);
        let cards = room.cards();
        let above = cards.iter().find(|card| card.thread == 1).expect("a card");
        assert_eq!(above.below[0].column, BoardColumn::Working);

        room.sorts(&asked, place, "So it is");
        let cards = room.cards().into_iter();
        assert_eq!(
            cards.filter(|card| card.thread == 2).count() == 1,
            has_card,
            "{place}"
        );
    }
}

#[test]
fn a_thread_below_a_settled_one_has_its_own_card() {
    let mut room = family();
    room.desk.settle_threads(MAIN, &[ThreadId(1)]);
    assert_eq!(shown(&mut room), [(2, vec![3]), (4, vec![])]);
}
