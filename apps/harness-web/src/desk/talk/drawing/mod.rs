mod body;
mod compare;
mod outline;
mod runs;
mod source;
mod work;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use flume::Sender;

use super::Talk;
use crate::desk::{Note, aside};
use crate::harness::names::Names;
use crate::link::body::Body;
use crate::link::change::{Asks, Row, Shape};
use crate::link::shown::images::images;
use crate::link::shown::opens::opens;
use crate::link::shown::{Beside, beside_text, row};
use crate::thread::ThreadId;
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::changes::Changes;
use crate::thread::transcript::{Content, Entry};
use body::Made;
use outline::Outline;
use source::Source;
pub use work::Compared;
use work::{Traces, Work, at, link_of, tool};

struct Seen {
    revision: u64,
    names: Arc<Names>,
    made: u64,
}

#[derive(Default)]
pub struct Drawing {
    roots: Vec<PathBuf>,
    traces: Traces,
    outline: Outline,
    seen: Option<Seen>,
    unfolded: BTreeSet<u64>,
    has_new_folds: bool,
    bodies: BTreeMap<u64, Arc<Body>>,
    built_from: HashMap<u64, (u64, u64)>,
}

fn opened<'a>(unfolded: &BTreeSet<u64>, thread: &Source<'a>) -> BTreeMap<u64, &'a Entry> {
    let transcript = thread.transcript();
    let permissions = thread.permissions().all().iter().map(|asked| &asked.tool);
    let questions = thread.questions().all().iter().map(|asking| &asking.tool);
    let asked = permissions.chain(questions);
    let asked = asked.filter_map(|tool| transcript.entries().get(transcript.tool_at(tool)?));
    let unfolded = unfolded.iter();
    let unfolded = unfolded.filter_map(|key| at(transcript.entries(), *key));
    let unfolded = unfolded.filter(|entry| {
        let tool = tool(entry);
        tool.is_some_and(|tool| link_of(thread, tool).is_none())
    });
    asked
        .chain(unfolded)
        .map(|entry| (entry.key, entry))
        .collect()
}

impl Drawing {
    fn follow(&mut self, thread: &Source, folder: &Path) -> [Option<Work>; 2] {
        if self.roots.first().is_none_or(|root| root != folder) {
            let roots = std::iter::once(folder.to_path_buf());
            self.roots = roots.chain(folder.canonicalize()).collect();
        }
        let transcript = thread.transcript();
        let entries = transcript.entries();
        let changed = match &self.seen {
            Some(seen) if Arc::ptr_eq(&seen.names, thread.names()) => {
                transcript.changes().since(seen.revision)
            }
            _ => Some(0),
        };
        if let Some(changed) = changed {
            let is_asked = |tool: &str| !thread.requested(tool).is_empty();
            self.traces.follow(thread, changed);
            self.outline.follow(entries, changed, is_asked);
        }
        self.outline.finish(thread.in_turn());
        let made = self.traces.made();
        let has_new_patch = self.seen.as_ref().is_some_and(|seen| seen.made != made);
        let has_new_folds = std::mem::take(&mut self.has_new_folds);
        let patches = if changed.is_some() || has_new_patch || has_new_folds {
            let opened = opened(&self.unfolded, thread);
            let patches = self.traces.patches_to_make(opened.values().copied());
            self.build(&opened, thread);
            patches
        } else {
            None
        };
        self.seen = Some(Seen {
            revision: transcript.changes().revision(),
            names: thread.names().clone(),
            made,
        });
        [patches, self.traces.counts_to_make(entries)]
    }

    fn build(&mut self, opened: &BTreeMap<u64, &Entry>, thread: &Source) {
        self.bodies.retain(|key, _| opened.contains_key(key));
        self.built_from.retain(|key, _| opened.contains_key(key));
        for (&key, entry) in opened {
            let from = (entry.revision, self.traces.made());
            let Some(tool) = tool(entry) else {
                continue;
            };
            if self.built_from.insert(key, from) == Some(from) {
                continue;
            }
            let is_permission = !thread.requested(&tool.id).permissions.is_empty();
            let made = self.traces.hashes(key).iter().map(|hash| Made {
                counts: self.traces.counts(*hash),
                patch: self.traces.patch(*hash),
            });
            let body = body::body(tool, is_permission, made);
            if self.bodies.get(&key).is_none_or(|shown| **shown != body) {
                self.bodies.insert(key, Arc::new(body));
            }
        }
    }

    fn path_of(&self, tool: &ToolCall) -> Option<String> {
        let path = tool.main_path()?;
        let mut inside = self.roots.iter();
        let inside = inside.find_map(|root| path.strip_prefix(root).ok());
        let inside = inside.filter(|inside| !inside.as_os_str().is_empty());
        let shown = inside.unwrap_or(path).display().to_string();
        (!tool.title.contains(&shown)).then_some(shown)
    }

    pub fn unfold(&mut self, entry: u64) {
        self.has_new_folds |= self.unfolded.insert(entry);
    }

    pub fn fold(&mut self, entry: u64) {
        self.has_new_folds |= self.unfolded.remove(&entry);
    }

    pub fn compared(&mut self, compared: Compared) {
        self.traces.take(compared);
    }

    pub fn shape(&self) -> &Arc<Shape> {
        self.outline.shape()
    }

    pub fn changes(&self) -> &Changes {
        self.traces.changes()
    }

    pub fn bodies(&self) -> &BTreeMap<u64, Arc<Body>> {
        &self.bodies
    }

    pub fn drawn(&self, entry: u64) -> u64 {
        self.traces.drawn(entry)
    }
}

struct Asker<'a> {
    thread: ThreadId,
    sub_agent: Option<&'a String>,
    inbox: &'a Sender<Note>,
}

impl Asker<'_> {
    fn compare(&self, work: [Option<Work>; 2]) {
        for work in work.into_iter().flatten() {
            let (thread, inbox) = (self.thread, self.inbox.clone());
            let sub_agent = self.sub_agent.cloned();
            aside("harness-diff", move || {
                let compared = work.go();
                let _ = inbox.send(Note::Compared {
                    thread,
                    sub_agent,
                    compared,
                });
            });
        }
    }
}

impl Talk {
    pub fn draw(&mut self) {
        self.redraw_asked();
        let asker = Asker {
            thread: self.thread.id,
            sub_agent: None,
            inbox: &self.inbox,
        };
        let source = Source::of_thread(&self.thread);
        asker.compare(self.drawing.follow(&source, &self.folder));
        for (id, shown) in self.runs.iter_mut() {
            let Some(run) = self.thread.run(id) else {
                continue;
            };
            let source = Source::of_run(&self.thread, run);
            let asker = Asker {
                sub_agent: Some(id),
                ..asker
            };
            asker.compare(shown.drawing.follow(&source, &self.folder));
        }
    }

    pub(super) fn row(
        &self,
        drawing: &Drawing,
        entry: &Entry,
        address: impl FnOnce() -> Option<String>,
    ) -> Row {
        let beside = match &entry.content {
            Content::Page(_) => Beside {
                address: address(),
                ..Beside::default()
            },
            Content::Tool(tool) => Beside {
                opens: opens(tool),
                images: images(&tool.images, &self.pictures),
                asks: self.asks(&tool.id),
                path: drawing.path_of(tool),
                counts: drawing.traces.counts_of(entry.key),
                thread: link_of(&Source::of_thread(&self.thread), tool).map(|linked| linked.0),
                ..Beside::default()
            },
            Content::Text(text) => beside_text(text, entry, (&self.thread, &self.pictures)),
            Content::Plan(_) => Beside::default(),
        };
        row(&entry.content, beside)
    }

    fn asks(&self, tool: &str) -> Option<Asks> {
        let requested = self.thread.requested(tool);
        if !requested.permissions.is_empty() {
            Some(Asks::Permission)
        } else if !requested.questions.is_empty() {
            Some(Asks::Question)
        } else {
            None
        }
    }
}
