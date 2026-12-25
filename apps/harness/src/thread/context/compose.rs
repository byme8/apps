use super::Context;
use super::cut::{BETWEEN, Choice, Picked, is_from_user};
use super::older::Older;
use super::text::{Frame, TAGS, harmless, length, written};
use crate::thread::topics::{Got, Told, Topic};
use crate::thread::transcript::Entry;

const OF_TOPICS: &str = "It was too long to be given whole, so it is compacted by topic. What is said about the topics was written by a small model; the entries below it, with their positions, are the original words. The tools reach the original of everything.";
const LONGEST_OPENING: usize = 16_000;
const NEWEST: usize = 16_000;

struct Composing<'a> {
    entries: &'a [&'a Entry],
    frame: Frame<'a>,
    last: &'a Topic,
    opening: Option<usize>,
}

impl Composing<'_> {
    fn fitting(&self, preface: &str) -> (String, Picked) {
        let choice = Choice {
            entries: self.entries,
            frame: self.frame,
            preface,
            opening: self.opening,
        };
        let is_wanted = |entry: &Entry, taken| taken < NEWEST || self.last.holds(entry.key);
        choice.fitting(is_wanted, true)
    }

    fn has_whole(&self, topic: &Topic, picked: &Picked) -> bool {
        let entries = self.entries.iter().enumerate();
        let mut of_topic = entries.filter(|(_, entry)| topic.holds(entry.key));
        of_topic.all(|(at, _)| picked.contains_key(&at))
    }
}

fn told(topic: &Topic, got: Got) -> Told {
    let text = match got {
        Got::Text => topic.text.as_str(),
        Got::Mention => topic.mention.as_str(),
        Got::Whole | Got::Counted => "",
    };
    Told {
        title: topic.title.clone(),
        ranges: topic.ranges.clone(),
        got,
        text: text.to_string(),
    }
}

pub fn compose(entries: &[&Entry], topics: &[Topic], frame: Frame) -> Option<Context> {
    let last = topics.iter().max_by_key(|topic| topic.reach())?;
    let opening = entries
        .iter()
        .position(|entry| is_from_user(entry) && last.holds(entry.key));
    let opening =
        opening.filter(|at| length(&written(entries[*at], frame.names)) <= LONGEST_OPENING);
    let composing = Composing {
        entries,
        frame,
        last,
        opening,
    };
    let older = Older::of(last, topics);
    let mut parts = vec![format!("{}\n{OF_TOPICS}", frame.head())];
    parts.extend(older.text().map(|text| harmless(text, &TAGS)));
    parts.push(harmless(format!("Topic now: {}", last.title), &TAGS));
    let (mut text, mut picked) = composing.fitting(&parts.join(BETWEEN));
    let is_last_whole = composing.has_whole(last, &picked);
    if !is_last_whole {
        parts.push(harmless(last.text.clone(), &TAGS));
        (text, picked) = composing.fitting(&parts.join(BETWEEN));
    }
    let mut parts: Vec<Told> = older
        .topics()
        .map(|topic| {
            let is_whole = composing.has_whole(topic, &picked);
            told(
                topic,
                if is_whole {
                    Got::Whole
                } else {
                    older.got(topic)
                },
            )
        })
        .collect();
    let got = if is_last_whole { Got::Whole } else { Got::Text };
    parts.push(told(last, got));
    Some(Context {
        text,
        entries: entries.len(),
        left_out: entries.len() - picked.len(),
        told: parts,
        why: None,
    })
}
