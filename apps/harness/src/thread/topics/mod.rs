mod check;
mod merge;
mod request;
mod run;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

pub use request::SmallRequest;
pub use run::{Preparing, Run, Step};

const MOST_RANGES: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub from: u64,
    pub to: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    pub number: u32,
    pub title: String,
    pub mention: String,
    pub is_finished: bool,
    pub builds_on: Vec<u32>,
    pub text: String,
    pub ranges: Vec<Range>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Got {
    Whole,
    Text,
    Mention,
    Counted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub title: String,
    pub ranges: Vec<Range>,
    pub got: Got,
    pub text: String,
}

#[derive(Default)]
pub struct Topics {
    list: Vec<Topic>,
    is_changed: bool,
    told: BTreeMap<u64, Vec<Told>>,
    untold: BTreeSet<u64>,
}

#[derive(Default)]
pub struct TopicsChange {
    pub list: Option<Vec<Topic>>,
    pub told: BTreeMap<u64, Vec<Told>>,
}

impl Topic {
    pub fn reach(&self) -> u64 {
        self.ranges.last().map_or(0, |range| range.to)
    }

    pub fn holds(&self, position: u64) -> bool {
        let mut ranges = self.ranges.iter();
        ranges.any(|range| (range.from..=range.to).contains(&position))
    }
}

pub fn reach(topics: &[Topic]) -> u64 {
    topics.iter().map(Topic::reach).max().unwrap_or(0)
}

pub fn listed(ranges: &[Range]) -> String {
    let named = if ranges.len() > MOST_RANGES {
        MOST_RANGES - 1
    } else {
        ranges.len()
    };
    let shown = ranges[..named].iter().map(|range| match range {
        Range { from, to } if from == to => from.to_string(),
        Range { from, to } => format!("{from} to {to}"),
    });
    let more = ranges.len() - named;
    let more = (more > 0).then(|| format!("{more} more stretches"));
    let parts: Vec<String> = shown.chain(more).collect();
    match parts.split_last() {
        Some((last, before)) if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => parts.concat(),
    }
}

impl Topics {
    pub fn kept(list: Vec<Topic>, told: BTreeMap<u64, Vec<Told>>, last_break: u64) -> Self {
        let is_cleared = |topic: &Topic| {
            let first = topic.ranges.first();
            first.is_some_and(|range| range.from <= last_break)
        };
        let has_cleared = list.iter().any(is_cleared);
        let mut topics = Self {
            list,
            told,
            ..Self::default()
        };
        if has_cleared {
            topics.forget();
        }
        topics
    }

    pub fn list(&self) -> &[Topic] {
        &self.list
    }

    pub fn told_at(&self, note: u64) -> &[Told] {
        self.told.get(&note).map_or(&[], Vec::as_slice)
    }

    fn replace(&mut self, list: Vec<Topic>) {
        self.list = list;
        self.is_changed = true;
    }

    pub fn forget(&mut self) {
        self.is_changed |= !self.list.is_empty();
        self.list.clear();
    }

    pub fn tell(&mut self, note: u64, told: Vec<Told>) {
        if !told.is_empty() {
            self.told.insert(note, told);
            self.untold.insert(note);
        }
    }

    pub fn take_back(&mut self, note: u64) {
        self.told.remove(&note);
        self.untold.remove(&note);
    }

    pub fn has_unsaved(&self) -> bool {
        self.is_changed || !self.untold.is_empty()
    }

    pub fn copied(&self) -> TopicsChange {
        TopicsChange {
            list: Some(self.list.clone()),
            told: self.told.clone(),
        }
    }

    pub fn collect(&mut self) -> TopicsChange {
        let untold = std::mem::take(&mut self.untold).into_iter();
        let told = untold.filter_map(|note| Some((note, self.told.get(&note)?.clone())));
        TopicsChange {
            told: told.collect(),
            list: std::mem::take(&mut self.is_changed).then(|| self.list.clone()),
        }
    }
}
