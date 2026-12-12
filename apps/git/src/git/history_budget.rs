use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Weak};

use super::history::{Content, DROPPED, Data, Draft, History, Known};

pub const BUDGET_BYTES: usize = 256 * 1024 * 1024;

type Buffer = *const u8;

#[derive(Default)]
pub struct Pool(HashMap<String, Weak<[u8]>>);

impl Pool {
    pub fn share(&mut self, known: &mut Known, draft: Option<&mut Draft>) {
        self.0.retain(|_, bytes| bytes.strong_count() > 0);
        let changes = draft.map(|d| &mut d.changes[..]).unwrap_or_default();
        let files = known.files.values_mut().map(|f| &mut f.content);
        let steps = changes
            .iter_mut()
            .flat_map(|c| [&mut c.before, &mut c.after]);
        for content in files.chain(steps) {
            let (Data::Held(bytes), Some(id)) = (&mut content.data, content.ids.last()) else {
                continue;
            };
            match self.0.get(id).and_then(Weak::upgrade) {
                Some(kept) => *bytes = kept,
                None => {
                    self.0.insert(id.clone(), Arc::downgrade(bytes));
                }
            }
        }
    }
}

#[derive(Default)]
struct PathUse {
    total: usize,
    oldest: VecDeque<(Buffer, usize)>,
}

fn held(content: &Content) -> Option<(Buffer, usize)> {
    match &content.data {
        Data::Held(bytes) => Some((bytes.as_ptr(), bytes.len())),
        _ => None,
    }
}

fn drop_if(content: &mut Content, dropped: &HashSet<Buffer>) {
    if held(content).is_some_and(|(at, _)| dropped.contains(&at)) {
        content.data = Data::Missing(DROPPED);
    }
}

pub fn fit(histories: &mut [&mut History], budget: usize) {
    let mut seen: HashSet<Buffer> = HashSet::new();
    let mut total = 0;
    let mut uses: HashMap<(usize, &str), PathUse> = HashMap::new();
    for (i, h) in histories.iter().enumerate() {
        for (path, f) in &h.known.files {
            if let Some((_, len)) = held(&f.content).filter(|(at, _)| seen.insert(*at)) {
                total += len;
                uses.entry((i, path)).or_default().total += len;
            }
        }
    }
    for (i, h) in histories.iter().enumerate() {
        for c in h.steps.iter().flat_map(|s| &s.changes) {
            for content in [&c.before, &c.after] {
                if let Some((at, len)) = held(content).filter(|(at, _)| seen.insert(*at)) {
                    total += len;
                    let of_path = uses.entry((i, &c.path)).or_default();
                    of_path.total += len;
                    of_path.oldest.push_back((at, len));
                }
            }
        }
    }
    let mut dropped = HashSet::new();
    let mut uses: Vec<PathUse> = uses.into_values().collect();
    let mut heaviest: BinaryHeap<(usize, usize)> =
        uses.iter().enumerate().map(|(i, u)| (u.total, i)).collect();
    while total > budget {
        let Some((_, i)) = heaviest.pop() else {
            break;
        };
        let u = &mut uses[i];
        if let Some((at, len)) = u.oldest.pop_front() {
            u.total -= len;
            total -= len;
            dropped.insert(at);
            heaviest.push((u.total, i));
        }
    }
    if total > budget {
        let mut known: Vec<(Buffer, usize)> = histories
            .iter()
            .flat_map(|h| h.known.files.values())
            .filter_map(|f| held(&f.content))
            .collect();
        known.sort_by_key(|(_, len)| std::cmp::Reverse(*len));
        for (at, len) in known {
            if total > budget && dropped.insert(at) {
                total -= len;
            }
        }
    }
    if dropped.is_empty() {
        return;
    }
    for h in histories {
        for c in h.steps.iter_mut().flat_map(|s| &mut s.changes) {
            drop_if(&mut c.before, &dropped);
            drop_if(&mut c.after, &dropped);
        }
        let in_known = |f: &super::history::KnownFile| {
            held(&f.content).is_some_and(|(at, _)| dropped.contains(&at))
        };
        if h.known.files.values().any(in_known) {
            for f in Arc::make_mut(&mut h.known).files.values_mut() {
                drop_if(&mut f.content, &dropped);
            }
        }
    }
}
