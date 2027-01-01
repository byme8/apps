#[cfg(test)]
mod tests;

use std::sync::Arc;

use super::runs::{self, folds};
use crate::link::change::{Run, Shape};
use crate::thread::transcript::{Content, Entry, Speaker};

struct Said {
    key: u64,
    opens_turn: bool,
}

#[derive(Default)]
pub struct Outline {
    runs: Vec<Run>,
    said: Vec<Said>,
    ends: Vec<u64>,
    hides_last_end: bool,
    is_working: bool,
    is_new: bool,
    shape: Arc<Shape>,
    #[cfg(test)]
    pub looked_at: usize,
}

fn said(entry: &Entry) -> Option<Said> {
    let Content::Text(text) = &entry.content else {
        return None;
    };
    let opens_turn = match text.speaker {
        Speaker::User if !text.is_steered => true,
        Speaker::Agent => false,
        _ => return None,
    };
    let key = entry.key;
    Some(Said { key, opens_turn })
}

pub fn position(entries: &[Entry], key: u64) -> usize {
    entries.partition_point(|entry| entry.key < key)
}

impl Outline {
    pub fn follow(
        &mut self,
        entries: &[Entry],
        changed: Option<u64>,
        is_working: bool,
        is_asked: impl Fn(&str) -> bool,
    ) {
        let has_turned = std::mem::replace(&mut self.is_working, is_working) != is_working;
        let Some(changed) = (if has_turned { Some(0) } else { changed }) else {
            return;
        };
        let from = position(entries, changed);
        let folds = |entry: &Entry| folds(entry, is_working, &is_asked);
        self.follow_runs(entries, from, changed, folds);
        self.follow_ends(&entries[from..], changed);
    }

    fn follow_runs(
        &mut self,
        entries: &[Entry],
        from: usize,
        changed: u64,
        folds: impl Fn(&Entry) -> bool,
    ) {
        let first_changed = self.runs.partition_point(|run| run.last < changed);
        let mut start = match self.runs.get(first_changed) {
            Some(run) => from.min(position(entries, run.first)),
            None => from,
        };
        if entries.get(from).is_some_and(&folds) {
            while start > 0 && folds(&entries[start - 1]) {
                start -= 1;
            }
        }
        let begins = entries.get(start).map_or(changed, |entry| entry.key);
        let kept = self.runs.partition_point(|run| run.last < begins);
        let before = self.runs.split_off(kept.min(first_changed));
        let kept = self.runs.len();
        self.runs.extend(runs::of(&entries[start..], folds));
        self.is_new |= self.runs[kept..] != before;
        #[cfg(test)]
        {
            self.looked_at += entries.len() - start;
        }
    }

    fn follow_ends(&mut self, tail: &[Entry], changed: u64) {
        let kept = self.said.partition_point(|said| said.key < changed);
        self.said.truncate(kept);
        let kept = self.ends.partition_point(|end| *end < changed);
        let sure = kept.saturating_sub(1);
        let before = self.ends[sure..].to_vec();
        self.ends.truncate(kept);
        if let Some(last) = self.said.last().filter(|said| !said.opens_turn)
            && self.ends.last() != Some(&last.key)
        {
            self.ends.push(last.key);
        }
        for said in tail.iter().filter_map(said) {
            if !said.opens_turn {
                if self.is_in_reply() {
                    self.ends.pop();
                }
                self.ends.push(said.key);
            }
            self.said.push(said);
        }
        self.is_new |= self.ends[sure..] != before;
    }

    fn is_in_reply(&self) -> bool {
        self.said.last().is_some_and(|said| !said.opens_turn)
    }

    pub fn finish(&mut self) {
        let hides_last_end = self.is_working && self.is_in_reply();
        if !std::mem::take(&mut self.is_new) && hides_last_end == self.hides_last_end {
            return;
        }
        self.hides_last_end = hides_last_end;
        let ends = self.ends.len() - usize::from(hides_last_end);
        self.shape = Arc::new(Shape {
            runs: self.runs.clone(),
            ends: self.ends[..ends].to_vec(),
        });
    }

    pub fn shape(&self) -> &Arc<Shape> {
        &self.shape
    }
}
