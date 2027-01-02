use serde::Deserialize;
use serde_json::Value;

use crate::thread::ending::{cut, cut_at};

const LONGEST_PROGRESS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Parked,
    Decide,
    Ready,
    Check,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sorted {
    pub place: Place,
    pub line: String,
    pub progress: String,
    pub is_risky: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Answer {
    says_next: bool,
    place: Place,
    line: String,
    progress: String,
    is_risky: bool,
}

fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn check(answer: Value) -> Option<Option<Sorted>> {
    let answer: Answer = serde_json::from_value(answer).ok()?;
    Some(answer.says_next.then(|| Sorted {
        place: answer.place,
        line: cut(&on_one_line(&answer.line)),
        progress: cut_at(&on_one_line(&answer.progress), LONGEST_PROGRESS),
        is_risky: answer.is_risky,
    }))
}
