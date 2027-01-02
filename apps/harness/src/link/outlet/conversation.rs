#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use super::Look;
use super::bodies::Bodies;
use crate::link::change::{Change, Entry, Row, Shape, Voice};
use crate::link::scope::Scope;
use crate::link::standing::Standing;
use crate::link::threads::Head;
use crate::thread::transcript;

struct Seen {
    revision: u64,
    drawn: u64,
    length: Option<usize>,
}

struct Above {
    scope: Option<Scope>,
    head: Option<Head>,
    standing: Standing,
    composed: u32,
}

#[derive(Default)]
pub struct Sent {
    above: Option<Above>,
    order: Vec<u64>,
    seen: HashMap<u64, Seen>,
    revision: u64,
    shape: Arc<Shape>,
    bodies: Bodies,
    #[cfg(test)]
    pub looked_at: usize,
}

fn keys(entries: &[transcript::Entry]) -> impl Iterator<Item = u64> {
    entries.iter().map(|entry| entry.key)
}

fn entry(look: &Look, entry: &transcript::Entry) -> Entry {
    Entry {
        key: entry.key,
        row: (look.draw)(entry),
    }
}

fn grown(entry: &transcript::Entry, from: usize) -> Option<&str> {
    match &entry.content {
        transcript::Content::Text(text) if text.text.len() > from => text.text.get(from..),
        _ => None,
    }
}

impl Seen {
    fn of(look: &Look, entry: &transcript::Entry, row: &Row) -> Self {
        let length = match row {
            Row::Text {
                voice: Voice::Agent | Voice::Thought,
                text,
                ..
            } => Some(text.len()),
            _ => None,
        };
        Self {
            revision: entry.revision,
            drawn: (look.drawn)(entry.key),
            length,
        }
    }
}

impl Sent {
    pub fn changes(&mut self, look: &Look) -> Vec<Change> {
        let above = self.above.replace(Above {
            scope: look.scope.cloned(),
            head: look.head.cloned(),
            standing: look.standing.clone(),
            composed: look.composed.number,
        });
        match above.filter(|above| above.scope.as_ref() == look.scope) {
            Some(above) => self.differences(look, &above),
            None => self.all(look),
        }
    }

    pub fn earlier(&mut self, look: &Look) -> Vec<Entry> {
        let entries: Vec<Entry> = look.entries.iter().map(|one| entry(look, one)).collect();
        let seen = look.entries.iter().zip(&entries);
        let seen = seen.map(|(entry, shown)| (entry.key, Seen::of(look, entry, &shown.row)));
        self.seen.extend(seen);
        self.order.splice(0..0, keys(look.entries));
        entries
    }

    pub fn body_due(&self) -> Option<Duration> {
        self.bodies.due()
    }

    fn all(&mut self, look: &Look) -> Vec<Change> {
        self.revision = look.changes.revision();
        self.order = keys(look.entries).collect();
        self.bodies = Bodies::default();
        self.shape = look.shape.clone();
        let entries: Vec<Entry> = look.entries.iter().map(|one| entry(look, one)).collect();
        let seen = look.entries.iter().zip(&entries);
        let seen = seen.map(|(entry, shown)| (entry.key, Seen::of(look, entry, &shown.row)));
        self.seen = seen.collect();
        let mut changes = vec![
            Change::Head {
                head: look.head.cloned(),
            },
            Change::Standing {
                standing: look.standing.clone(),
            },
            Change::Composed {
                composed: look.composed.clone(),
            },
            Change::Picture {
                scope: look.scope.cloned(),
                entries,
            },
            Change::Shape {
                shape: Shape::clone(look.shape),
            },
        ];
        changes.extend(self.bodies.changes(look));
        changes
    }

    fn differences(&mut self, look: &Look, above: &Above) -> Vec<Change> {
        let mut changes = Vec::new();
        if above.head.as_ref() != look.head {
            let head = look.head.cloned();
            changes.push(Change::Head { head });
        }
        if above.standing != *look.standing {
            let standing = look.standing.clone();
            changes.push(Change::Standing { standing });
        }
        if above.composed != look.composed.number {
            let composed = look.composed.clone();
            changes.push(Change::Composed { composed });
        }
        if let Some(changed) = look.changes.since(self.revision) {
            self.revision = look.changes.revision();
            self.entry_changes(look, changed, &mut changes);
        }
        if !Arc::ptr_eq(&self.shape, look.shape) {
            if self.shape != *look.shape {
                let shape = Shape::clone(look.shape);
                changes.push(Change::Shape { shape });
            }
            self.shape = look.shape.clone();
        }
        changes.extend(self.bodies.changes(look));
        changes
    }

    fn entry_changes(&mut self, look: &Look, changed: u64, changes: &mut Vec<Change>) {
        let from = look.entries.partition_point(|entry| entry.key < changed);
        let tail = &look.entries[from..];
        #[cfg(test)]
        {
            self.looked_at += tail.len();
        }
        let rows = tail.iter();
        let rows = rows.filter_map(|entry| self.difference(look, entry));
        let (entries, grown): (Vec<_>, Vec<_>) =
            rows.partition(|change| matches!(change, Change::Entry { .. }));
        changes.extend(entries.into_iter().chain(grown));
        let kept = self.order.partition_point(|key| *key < changed);
        if !keys(tail).eq(self.order[kept..].iter().copied()) {
            let before = self.order.split_off(kept);
            self.order.extend(keys(tail));
            for key in before {
                if self.order.binary_search(&key).is_err() {
                    self.seen.remove(&key);
                    self.bodies.remove(&key);
                }
            }
            let keys = self.order.clone();
            changes.push(Change::Order { keys });
        }
    }

    fn difference(&mut self, look: &Look, one: &transcript::Entry) -> Option<Change> {
        let drawn = (look.drawn)(one.key);
        let seen = self.seen.get_mut(&one.key);
        if let Some(seen) = seen
            && seen.drawn == drawn
        {
            if seen.revision == one.revision {
                return None;
            }
            if let Some(length) = &mut seen.length
                && let Some(more) = grown(one, *length)
            {
                seen.revision = one.revision;
                *length += more.len();
                return Some(Change::Grew {
                    key: one.key,
                    text: more.to_string(),
                });
            }
        }
        let entry = entry(look, one);
        self.seen.insert(one.key, Seen::of(look, one, &entry.row));
        Some(Change::Entry { entry })
    }
}
