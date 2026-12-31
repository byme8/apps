use super::super::answer::ANSWER_MAX;

const NOTE_ROOM: usize = 400;
const PAGED: &str = "\n[0-";
const NEXT: &str = " · next from: ";

pub enum Problem {
    Reason(String),
    Stale { address: String, text: String },
}

impl From<String> for Problem {
    fn from(reason: String) -> Self {
        Self::Reason(reason)
    }
}

#[derive(Default)]
pub struct Refusal {
    reasons: Vec<String>,
    stale: Vec<(String, String)>,
}

impl Refusal {
    pub fn reason(&mut self, reason: String) {
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
        }
    }

    pub fn add(&mut self, problem: Problem) {
        match problem {
            Problem::Reason(reason) => self.reason(reason),
            Problem::Stale { address, text } => {
                if self.stale.iter().all(|(known, _)| *known != address) {
                    self.stale.push((address, text));
                }
            }
        }
    }

    pub fn into_result(self) -> Result<(), String> {
        if self.reasons.is_empty() && self.stale.is_empty() {
            return Ok(());
        }
        let mut text = String::from("Nothing was written.");
        for reason in &self.reasons {
            text.push(' ');
            text.push_str(reason);
        }
        text = text.chars().take(ANSWER_MAX / 2).collect();
        if !self.stale.is_empty() {
            text.push_str(" Changed since you read it; the present text and mark:");
        }
        let mut left = Vec::new();
        for (address, shown) in &self.stale {
            let used = text.chars().count() + NOTE_ROOM;
            match fitted(shown, address, ANSWER_MAX.saturating_sub(used)) {
                Some(part) => {
                    text.push_str("\n\n");
                    text.push_str(&part);
                }
                None => left.push(address.as_str()),
            }
        }
        if !left.is_empty() {
            text.push_str("\n\nThese changed too, read them again: ");
            text.push_str(&left.join(", "));
        }
        Err(text.chars().take(ANSWER_MAX).collect())
    }
}

fn fitted(shown: &str, address: &str, room: usize) -> Option<String> {
    let paged = shown.rfind(PAGED).filter(|at| {
        let end = &shown[at + 1..];
        end.contains(NEXT) && !end.contains('\n')
    });
    let shown = paged.map_or(shown, |at| &shown[..at]);
    if paged.is_none() && shown.chars().count() <= room {
        return Some(shown.to_string());
    }
    if room < ANSWER_MAX / 4 {
        return None;
    }
    let part: String = shown.chars().take(room).collect();
    let part = part.rfind('\n').map_or(part.as_str(), |at| &part[..at]);
    Some(format!("{part}\n[Cut here. Read {address} for the rest.]"))
}
