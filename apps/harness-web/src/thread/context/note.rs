use super::Context;
use crate::server::small::SmallFailure;
use crate::thread::topics::{Got, Preparing};

const SENSELESS: &str = "the answer of the small model made no sense";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    Failed(SmallFailure),
    Senseless,
}

pub fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut shown = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            shown.push(',');
        }
        shown.push(digit);
    }
    shown
}

fn entries(count: usize) -> &'static str {
    if count == 1 { "entry" } else { "entries" }
}

impl Why {
    fn text(&self) -> &str {
        match self {
            Self::Senseless => SENSELESS,
            Self::Failed(SmallFailure::TimeOut) => "the small model took too long",
            Self::Failed(SmallFailure::Refused) => "the small model refused",
            Self::Failed(SmallFailure::Limit) => "the usage limit is reached",
            Self::Failed(SmallFailure::SignIn) => "you are not signed in",
            Self::Failed(SmallFailure::Other(message)) => message.trim().trim_end_matches('.'),
        }
    }
}

impl Context {
    pub fn note(&self, agent: &str) -> String {
        let all = grouped(self.entries);
        let word = entries(self.entries);
        let sent = format!("{all} earlier {word} of this conversation to {agent}");
        if self.left_out == 0 {
            return format!("Sent {sent}.");
        }
        if !self.told.is_empty() {
            let compacted = grouped(self.left_out);
            let topics = self.told.iter().filter(|told| told.got != Got::Whole);
            return match topics.count() {
                1 => format!("Sent {sent}, {compacted} of them compacted."),
                topics => {
                    format!("Sent {sent}, {compacted} of them compacted into {topics} topics.")
                }
            };
        }
        let whole = grouped(self.entries - self.left_out);
        let cut = format!("Sent {whole} of {sent}. It can look up the rest.");
        match &self.why {
            Some(why) => format!("{cut} The topics were not found: {}.", why.text()),
            None => cut,
        }
    }
}

impl Preparing {
    pub fn text(&self) -> String {
        let word = entries(self.entries);
        let all = grouped(self.entries);
        let finding = format!("Finding the topics of {all} earlier {word}");
        if self.parts > 1 {
            format!("{finding}, part {} of {}", self.part, self.parts)
        } else {
            finding
        }
    }
}
