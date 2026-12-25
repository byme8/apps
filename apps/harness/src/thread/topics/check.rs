use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;

use super::Topic;

const LONGEST_TITLE: usize = 80;
const LONGEST_MENTION: usize = 300;
const LONGEST_TEXT: usize = 4_000;
const LONGEST_LAST_TEXT: usize = 8_000;

#[derive(Deserialize)]
pub struct Answer {
    pub segments: Vec<Segment>,
    pub topics: Vec<Described>,
}

#[derive(Deserialize)]
pub struct Segment {
    pub from: u64,
    pub topic: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Described {
    pub number: u32,
    pub title: String,
    pub mention: String,
    pub is_finished: bool,
    builds_on: Vec<i64>,
    pub text: String,
    #[serde(skip)]
    pub needs: Vec<u32>,
}

fn one_line(text: &str, longest: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");

    line.chars().take(longest).collect()
}

fn cut_at_line(text: &str, longest: usize) -> String {
    let text = text.trim();
    let Some((end, _)) = text.char_indices().nth(longest) else {
        return text.to_string();
    };
    let kept = &text[..end];
    let end = kept.rfind('\n').or_else(|| kept.rfind(' '));

    kept[..end.unwrap_or(kept.len())].trim_end().to_string()
}

fn are_in_place(segments: &[Segment], positions: &[u64]) -> bool {
    let grows = segments.windows(2).all(|pair| pair[0].from < pair[1].from);
    let is_given = |segment: &Segment| positions.binary_search(&segment.from).is_ok();

    segments.first().map(|segment| segment.from) == positions.first().copied()
        && grows
        && segments.iter().all(is_given)
}

impl Described {
    fn repair(&mut self, numbers: &BTreeSet<u32>, is_last: bool) {
        let longest = if is_last {
            LONGEST_LAST_TEXT
        } else {
            LONGEST_TEXT
        };
        let title = one_line(&self.title, LONGEST_TITLE);
        let needed = self.builds_on.iter();
        let needed = needed.filter_map(|number| u32::try_from(*number).ok());
        let needed: BTreeSet<u32> = needed
            .filter(|number| *number != self.number && numbers.contains(number))
            .collect();

        self.title = if title.is_empty() {
            format!("Topic {}", self.number)
        } else {
            title
        };
        self.mention = one_line(&self.mention, LONGEST_MENTION);
        self.text = cut_at_line(&self.text, longest);
        self.needs = needed.into_iter().collect();
    }
}

pub fn check(answer: Value, positions: &[u64], known: &[Topic]) -> Option<Answer> {
    let mut answer: Answer = serde_json::from_value(answer).ok()?;
    let described: BTreeSet<u32> = answer.topics.iter().map(|topic| topic.number).collect();
    let mut numbers: BTreeSet<u32> = known.iter().map(|topic| topic.number).collect();
    let used: BTreeSet<u32> = answer.segments.iter().map(|s| s.topic).collect();
    let has_each_once = described.len() == answer.topics.len();
    let are_new_used = described.difference(&numbers).all(|new| used.contains(new));

    numbers.extend(&described);

    if !has_each_once
        || !are_new_used
        || !used.is_subset(&numbers)
        || !are_in_place(&answer.segments, positions)
    {
        return None;
    }

    let last = answer.segments.last()?.topic;

    for topic in &mut answer.topics {
        topic.repair(&numbers, topic.number == last);
    }

    let mut texts = answer
        .topics
        .iter()
        .map(|topic| (topic.number, &topic.text));
    let text = texts.find(|(number, _)| *number == last);
    let mut kept = known.iter().map(|topic| (topic.number, &topic.text));
    let (_, text) = text.or_else(|| kept.find(|(number, _)| *number == last))?;

    (!text.is_empty()).then_some(answer)
}
