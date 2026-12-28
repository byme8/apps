use std::collections::{BTreeMap, BTreeSet};

use super::text::length;
use crate::thread::topics::{Got, Topic, listed};

const TITLE: &str = "Earlier topics, compacted:";
const MOST: usize = 16_000;
const COUNTED_LINE: usize = 100;
const TEXTS_FIRST: usize = 8_000;

pub struct Older<'a> {
    topics: Vec<&'a Topic>,
    needed: BTreeSet<u32>,
    lines: BTreeMap<u32, String>,
    texts: BTreeMap<u32, String>,
    room: usize,
}

fn needed_by(last: &Topic, topics: &[Topic]) -> BTreeSet<u32> {
    let mut needed = BTreeSet::new();
    let mut to_visit = last.builds_on.clone();
    while let Some(number) = to_visit.pop() {
        let topic = topics.iter().find(|topic| topic.number == number);
        if let Some(topic) = topic.filter(|_| number != last.number)
            && needed.insert(number)
        {
            to_visit.extend(&topic.builds_on);
        }
    }
    needed
}

fn line_of(topic: &Topic) -> String {
    let state = if topic.is_finished {
        ""
    } else {
        ", still open"
    };
    let positions = listed(&topic.ranges);
    format!(
        "- {} (positions {positions}{state}): {}",
        topic.title, topic.mention
    )
}

fn text_of(topic: &Topic) -> String {
    format!("Topic \"{}\":\n{}", topic.title, topic.text)
}

impl<'a> Older<'a> {
    pub fn of(last: &Topic, topics: &'a [Topic]) -> Self {
        let mut older: Vec<&Topic> = topics.iter().filter(|t| t.number != last.number).collect();
        older.sort_by_key(|topic| std::cmp::Reverse(topic.reach()));
        let mut told = Self {
            topics: older,
            needed: needed_by(last, topics),
            lines: BTreeMap::new(),
            texts: BTreeMap::new(),
            room: MOST - TITLE.len() - COUNTED_LINE,
        };
        told.take_lines(true);
        told.take_texts(TEXTS_FIRST);
        told.take_lines(false);
        told.take_texts(MOST);
        told
    }

    pub fn topics(&self) -> impl Iterator<Item = &'a Topic> {
        self.topics.iter().copied()
    }

    fn take(&mut self, text: &str) -> bool {
        let left = self.room.checked_sub(length(text) + 2);
        self.room = left.unwrap_or(self.room);
        left.is_some()
    }

    fn take_lines(&mut self, are_needed: bool) {
        for topic in self.topics.clone() {
            if self.needed.contains(&topic.number) != are_needed {
                continue;
            }
            let line = line_of(topic);
            if !self.take(&line) {
                break;
            }
            self.lines.insert(topic.number, line);
        }
    }

    fn take_texts(&mut self, most: usize) {
        let mut left = most;
        for topic in self.topics.clone() {
            let is_told =
                !self.lines.contains_key(&topic.number) || self.texts.contains_key(&topic.number);
            if !self.needed.contains(&topic.number) || is_told || topic.text.is_empty() {
                continue;
            }
            let text = text_of(topic);
            if length(&text) <= left && self.take(&text) {
                left -= length(&text);
                self.texts.insert(topic.number, text);
            }
        }
    }

    pub fn got(&self, topic: &Topic) -> Got {
        if self.texts.contains_key(&topic.number) {
            Got::Text
        } else if self.lines.contains_key(&topic.number) {
            Got::Mention
        } else {
            Got::Counted
        }
    }

    fn counted(&self) -> Option<String> {
        let counted = self.topics.iter().filter(|t| self.got(t) == Got::Counted);
        let starts = counted.clone().filter_map(|topic| topic.ranges.first());
        let from = starts.map(|range| range.from).min()?;
        let to = counted.clone().map(|topic| topic.reach()).max()?;
        Some(match counted.count() {
            1 => format!("- 1 more topic, somewhere in positions {from} to {to}"),
            count => format!("- {count} more topics, somewhere in positions {from} to {to}"),
        })
    }

    pub fn text(&self) -> Option<String> {
        if self.topics.is_empty() {
            return None;
        }
        let lines = self.topics.iter().filter_map(|t| self.lines.get(&t.number));
        let lines: Vec<String> = lines.cloned().chain(self.counted()).collect();
        let texts = self.topics.iter().filter_map(|t| self.texts.get(&t.number));
        let mut parts = vec![format!("{TITLE}\n{}", lines.join("\n"))];
        parts.extend(texts.cloned());
        Some(parts.join("\n\n"))
    }
}
