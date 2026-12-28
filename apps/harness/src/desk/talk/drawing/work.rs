use std::collections::{BTreeSet, HashMap, HashSet};

use super::compare::{Difference, hash_of};
use super::outline::position;
use super::source::Source;
use crate::link::change::Counts;
use crate::server::event::FileDiff;
use crate::thread::ThreadId;
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::changes::Changes;
use crate::thread::transcript::{Content, Entry, Text};

const AT_ONCE: usize = 50;
const BYTES_AT_ONCE: usize = 8 * 1024 * 1024;

#[derive(Default)]
pub struct Compared {
    pub counts: Vec<(u64, Counts)>,
    pub patches: Vec<(u64, String)>,
}

pub struct Work {
    diffs: Vec<(u64, FileDiff)>,
    makes_patches: bool,
}

impl Work {
    pub fn go(self) -> Compared {
        let mut compared = Compared::default();
        for (hash, diff) in &self.diffs {
            let difference = Difference::of(diff);
            compared.counts.push((*hash, difference.counts()));
            if self.makes_patches {
                compared.patches.push((*hash, difference.patch()));
            }
        }
        compared
    }
}

struct Trace {
    revision: u64,
    diffs: Vec<u64>,
    link: Option<ThreadId>,
    writer: Option<(bool, String)>,
    drawn: u64,
}

#[derive(Default)]
pub struct Traces {
    traces: HashMap<u64, Trace>,
    changes: Changes,
    uncounted: BTreeSet<u64>,
    counts: HashMap<u64, Counts>,
    patches: HashMap<u64, String>,
    patching: HashSet<u64>,
    is_counting: bool,
    made: u64,
}

pub fn at(entries: &[Entry], key: u64) -> Option<&Entry> {
    let entry = entries.get(position(entries, key));
    entry.filter(|entry| entry.key == key)
}

pub fn tool(entry: &Entry) -> Option<&ToolCall> {
    match &entry.content {
        Content::Tool(tool) => Some(tool),
        Content::Text(_) | Content::Plan(_) | Content::Page(_) => None,
    }
}

pub fn link_of(thread: &Source, tool: &ToolCall) -> Option<ThreadId> {
    let linked = tool.linked_thread();
    linked.filter(|linked| thread.names().holds(*linked))
}

fn writer_of(thread: &Source, entry: &Entry) -> Option<(bool, String)> {
    let Content::Text(Text { from, .. }) = &entry.content else {
        return None;
    };
    let (sender, names) = (from.as_ref()?, thread.names());
    let is_there = names.holds(sender.thread);
    Some((is_there, names.sender(sender).to_string()))
}

impl Traces {
    pub fn follow(&mut self, thread: &Source, changed: u64) {
        self.changes.note(changed);
        let entries = thread.transcript().entries();
        for entry in &entries[position(entries, changed)..] {
            let (tool, writer) = (tool(entry), writer_of(thread, entry));
            if tool.is_none() && writer.is_none() {
                continue;
            }
            let link = tool.and_then(|tool| link_of(thread, tool));
            let diffs = || tool.into_iter().flat_map(ToolCall::diffs);
            let hashes = || diffs().map(hash_of).collect();
            let trace = self.traces.entry(entry.key).or_insert_with(|| Trace {
                revision: entry.revision,
                diffs: hashes(),
                link,
                writer: writer.clone(),
                drawn: 0,
            });
            if trace.revision != entry.revision {
                trace.revision = entry.revision;
                trace.diffs = hashes();
            }
            if trace.link != link || trace.writer != writer {
                (trace.link, trace.writer) = (link, writer);
                trace.drawn += 1;
            }
            let is_counted = |hash| self.counts.contains_key(hash);
            if !trace.diffs.iter().all(is_counted) {
                self.uncounted.insert(entry.key);
            }
        }
    }

    pub fn changes(&self) -> &Changes {
        &self.changes
    }

    pub fn drawn(&self, entry: u64) -> u64 {
        self.traces.get(&entry).map_or(0, |trace| trace.drawn)
    }

    pub fn made(&self) -> u64 {
        self.made
    }

    pub fn hashes(&self, entry: u64) -> &[u64] {
        let trace = self.traces.get(&entry);
        trace.map_or(&[], |trace| trace.diffs.as_slice())
    }

    pub fn counts(&self, hash: u64) -> Option<&Counts> {
        self.counts.get(&hash)
    }

    pub fn patch(&self, hash: u64) -> Option<&String> {
        self.patches.get(&hash)
    }

    pub fn counts_of(&self, entry: u64) -> Option<Counts> {
        let counts = self.hashes(entry).iter().map(|hash| self.counts(*hash));
        let counts: Vec<&Counts> = counts.collect::<Option<_>>()?;
        (!counts.is_empty()).then(|| Counts {
            added: counts.iter().map(|counts| counts.added).sum(),
            removed: counts.iter().map(|counts| counts.removed).sum(),
        })
    }

    pub fn take(&mut self, compared: Compared) {
        if compared.patches.is_empty() {
            self.is_counting = false;
        }
        let mut new = HashSet::new();
        for (hash, counts) in compared.counts {
            if self.counts.insert(hash, counts).is_none() {
                new.insert(hash);
            }
        }
        self.uncounted.retain(|key| {
            let Some(trace) = self.traces.get_mut(key) else {
                return false;
            };
            if trace.diffs.iter().any(|hash| new.contains(hash)) {
                trace.drawn += 1;
                self.changes.note(*key);
            }
            let is_counted = |hash| self.counts.contains_key(hash);
            !trace.diffs.iter().all(is_counted)
        });
        for (hash, patch) in compared.patches {
            if self.patching.remove(&hash) {
                self.patches.insert(hash, patch);
                self.made += 1;
            }
        }
    }

    fn diffs<'a>(&self, entry: &'a Entry) -> impl Iterator<Item = (u64, &'a FileDiff)> {
        let hashes = self.hashes(entry.key).iter().copied();
        hashes.zip(tool(entry).into_iter().flat_map(ToolCall::diffs))
    }

    pub fn patches_to_make<'a>(&mut self, opened: impl Iterator<Item = &'a Entry>) -> Option<Work> {
        let wanted: HashMap<u64, &FileDiff> = opened.flat_map(|entry| self.diffs(entry)).collect();
        self.patches.retain(|hash, _| wanted.contains_key(hash));
        self.patching.retain(|hash| wanted.contains_key(hash));
        let is_missing =
            |hash: &u64| !self.patches.contains_key(hash) && !self.patching.contains(hash);
        let missing = wanted.into_iter().filter(|(hash, _)| is_missing(hash));
        let diffs: Vec<(u64, FileDiff)> =
            missing.map(|(hash, diff)| (hash, diff.clone())).collect();
        self.patching.extend(diffs.iter().map(|(hash, _)| *hash));
        (!diffs.is_empty()).then_some(Work {
            diffs,
            makes_patches: true,
        })
    }

    pub fn counts_to_make(&mut self, entries: &[Entry]) -> Option<Work> {
        if self.is_counting {
            return None;
        }
        let mut taken = HashSet::new();
        let mut bytes = 0;
        let newest_first = self.uncounted.iter().rev();
        let newest_first = newest_first.filter_map(|key| at(entries, *key));
        let newest_first = newest_first.flat_map(|entry| self.diffs(entry));
        let diffs: Vec<(u64, FileDiff)> = newest_first
            .filter(|(hash, _)| !self.counts.contains_key(hash) && !self.patching.contains(hash))
            .filter(|(hash, _)| taken.insert(*hash))
            .take(AT_ONCE)
            .take_while(|(_, diff)| {
                let fits = bytes < BYTES_AT_ONCE;
                bytes += diff.old.as_ref().map_or(0, String::len) + diff.new.len();
                fits
            })
            .map(|(hash, diff)| (hash, diff.clone()))
            .collect();
        self.is_counting = !diffs.is_empty();
        self.is_counting.then_some(Work {
            diffs,
            makes_patches: false,
        })
    }
}
