use std::collections::{HashMap, HashSet};

use super::cards::{Card, Label};
use crate::store::record::Record;
use crate::thread::ThreadId;

pub type Records<'a> = HashMap<ThreadId, &'a Record>;

fn is_shown_anyway(card: &Card) -> bool {
    let calls = card
        .label
        .is_some_and(|label| !matches!(label, Label::Check | Label::Reply));
    calls || card.works()
}

pub fn with_own_card(records: &Records, cards: &[(&Record, Card)]) -> HashSet<ThreadId> {
    let has_own = |(record, card): &&(&Record, Card)| {
        let parent = record.parent.and_then(|parent| records.get(&parent));
        let is_below = parent.is_some_and(|parent| parent.is_listed());
        !is_below || record.task.is_some() || is_shown_anyway(card)
    };
    let own = cards.iter().filter(has_own);
    own.map(|(record, _)| record.id).collect()
}

pub fn holder_of(records: &Records, own: &HashSet<ThreadId>, thread: ThreadId) -> Option<ThreadId> {
    let parent = |thread: &ThreadId| records.get(thread)?.parent;
    std::iter::successors(parent(&thread), parent).find(|above| own.contains(above))
}
