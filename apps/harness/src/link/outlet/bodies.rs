use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::Look;
use crate::link::body::{Body, Part};
use crate::link::change::Change;

pub const BETWEEN_GROWTHS: Duration = Duration::from_millis(250);

struct SentBody {
    body: Arc<Body>,
    at: Instant,
}

#[derive(Default)]
pub struct Bodies {
    sent: HashMap<u64, SentBody>,
    due: Option<Instant>,
}

fn has_only_grown(old: &Body, new: &Body) -> bool {
    let is_same = |(old, new): (&Part, &Part)| match (old, new) {
        (
            Part::Text {
                text: old,
                language: was,
                is_cut: false,
            },
            Part::Text {
                text: new,
                language,
                is_cut: false,
            },
        ) => was == language && new.starts_with(old.as_str()),
        _ => old == new,
    };
    old.command == new.command
        && old.paths == new.paths
        && old.fields == new.fields
        && old.parts.len() == new.parts.len()
        && old.parts.iter().zip(&new.parts).all(is_same)
}

impl Bodies {
    pub fn due(&self) -> Option<Duration> {
        let due = self.due?;
        Some(due.saturating_duration_since(Instant::now()))
    }

    pub fn remove(&mut self, key: &u64) {
        self.sent.remove(key);
    }

    pub fn changes(&mut self, look: &Look) -> Vec<Change> {
        self.sent.retain(|key, _| look.bodies.contains_key(key));
        self.due = None;
        let now = Instant::now();
        let mut changes = Vec::new();
        for (&key, body) in look.bodies {
            if let Some(sent) = self.sent.get(&key) {
                if Arc::ptr_eq(&sent.body, body) {
                    continue;
                }
                let next = sent.at + BETWEEN_GROWTHS;
                if now < next && has_only_grown(&sent.body, body) {
                    let due = self.due.map_or(next, |due| due.min(next));
                    self.due = Some(due);
                    continue;
                }
            }
            let body = body.clone();
            changes.push(Change::Body {
                key,
                body: Body::clone(&body),
            });
            self.sent.insert(key, SentBody { body, at: now });
        }
        changes
    }
}
