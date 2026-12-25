use std::collections::BTreeMap;

use super::LIMIT;
use super::text::{Frame, TAIL, length, written};
use crate::thread::transcript::{Content, Entry, Speaker};

pub const BETWEEN: &str = "\n\n";
const GAP_LINE: usize = 60;
const TINY: usize = 200;

pub type Picked = BTreeMap<usize, String>;

pub struct Choice<'a> {
    pub entries: &'a [&'a Entry],
    pub frame: Frame<'a>,
    pub preface: &'a str,
    pub opening: Option<usize>,
}

struct Taken {
    picked: Picked,
    room: usize,
}

fn room(preface: &str) -> usize {
    LIMIT.saturating_sub(length(preface) + length(TAIL) + BETWEEN.len())
}

pub fn whole(entries: &[&Entry], frame: Frame) -> Option<String> {
    let head = frame.head();
    let mut room = room(&head);
    let mut picked = Picked::new();
    for (at, entry) in entries.iter().enumerate() {
        let text = written(entry, frame.names);
        room = room.checked_sub(length(&text) + BETWEEN.len())?;
        picked.insert(at, text);
    }
    Some(put_together(&head, entries, &picked))
}

pub fn is_from_user(entry: &Entry) -> bool {
    matches!(&entry.content, Content::Text(text) if text.speaker == Speaker::User)
}

fn gap(left_out: &[&Entry]) -> Option<String> {
    let (first, last) = (left_out.first()?.key, left_out.last()?.key);
    Some(match left_out.len() {
        1 => format!("[Left out: 1 entry, position {first}.]"),
        count => format!("[Left out: {count} entries, positions {first} to {last}.]"),
    })
}

fn put_together(preface: &str, entries: &[&Entry], picked: &Picked) -> String {
    let mut parts = vec![preface.to_string()];
    let mut next = 0;
    for (at, text) in picked {
        parts.extend(gap(&entries[next..*at]));
        parts.push(text.clone());
        next = at + 1;
    }
    parts.extend(gap(&entries[next..]));
    format!("{}\n{TAIL}", parts.join(BETWEEN))
}

impl Choice<'_> {
    fn newest(&self, is_wanted: impl Fn(&Entry, usize) -> bool) -> Taken {
        let Self { entries, frame, .. } = *self;
        let mut room = room(self.preface);
        let mut picked = Picked::new();
        if let Some(at) = self.opening {
            let text = written(entries[at], frame.names);
            if let Some(left) = room.checked_sub(length(&text) + BETWEEN.len()) {
                room = left;
                picked.insert(at, text);
            }
        }
        let mut is_in_gap = false;
        let mut taken = 0;
        for (at, entry) in entries.iter().enumerate().rev() {
            if picked.contains_key(&at) {
                is_in_gap = false;
                continue;
            }
            let is_wanted = is_wanted(entry, taken);
            let text = if is_wanted {
                written(entry, frame.names)
            } else {
                String::new()
            };
            let needed = length(&text) + BETWEEN.len();
            if is_wanted && let Some(left) = room.checked_sub(needed) {
                room = left;
                taken += needed;
                picked.insert(at, text);
                is_in_gap = false;
                continue;
            }
            if !is_in_gap {
                room = room.saturating_sub(GAP_LINE);
                is_in_gap = true;
            }
            if is_wanted && needed < TINY {
                break;
            }
        }
        Taken { picked, room }
    }

    fn fill(&self, taken: &mut Taken) {
        for (at, entry) in self.entries.iter().enumerate().rev() {
            if taken.picked.contains_key(&at) {
                continue;
            }
            let text = written(entry, self.frame.names);
            let needed = length(&text) + BETWEEN.len();
            if let Some(left) = taken.room.checked_sub(needed + GAP_LINE) {
                taken.room = left;
                taken.picked.insert(at, text);
            } else if needed < TINY {
                return;
            }
        }
    }

    pub fn fitting(
        &self,
        is_wanted: impl Fn(&Entry, usize) -> bool,
        fills: bool,
    ) -> (String, Picked) {
        let mut taken = self.newest(is_wanted);
        if fills {
            self.fill(&mut taken);
        }
        let mut picked = taken.picked;
        loop {
            let text = put_together(self.preface, self.entries, &picked);
            let mut oldest = picked
                .keys()
                .copied()
                .filter(|at| Some(*at) != self.opening);
            let dropped = oldest.next().or(picked.keys().next().copied());
            match dropped {
                Some(at) if length(&text) > LIMIT => {
                    picked.remove(&at);
                }
                _ => return (text, picked),
            }
        }
    }
}

pub fn cut(entries: &[&Entry], frame: Frame) -> (String, usize) {
    let choice = Choice {
        entries,
        frame,
        preface: &frame.head(),
        opening: entries.iter().position(|entry| is_from_user(entry)),
    };
    let (text, picked) = choice.fitting(|_, _| true, false);
    (text, entries.len() - picked.len())
}
