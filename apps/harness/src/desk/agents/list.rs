use std::collections::HashMap;

use super::{joined, on_one_line, quoted, title_of};
use crate::desk::board::cards::{Card, Column, Label};
use crate::list::model::Mark;
use crate::server::harness_call::Called;
use crate::store::record::{GroupRecord, Record, Saved};
use crate::store::standing::Standing;
use crate::store::tree::Tree;
use crate::thread::ThreadId;

const LONGEST: usize = 30_000;
const ROOM_TO_GO_ON: usize = 40;
const WORKING: &str = "working";
const WAITING: &str = "waiting for the user";

fn state(mark: Mark) -> &'static str {
    match mark {
        Mark::None | Mark::Finished => "idle",
        Mark::Working => WORKING,
        Mark::Held | Mark::Asking | Mark::Waiting => WAITING,
        Mark::Failed => "failed",
    }
}

pub fn state_now(thread: ThreadId, mark: Mark) -> Option<String> {
    let number = thread.0;
    match state(mark) {
        WORKING => Some(format!(
            "Thread {number} is working now, so more will follow. Reading it again at once shows little more."
        )),
        WAITING => Some(format!("Thread {number} is waiting for the user now.")),
        _ => None,
    }
}

fn origin(saved: &Saved, record: &Record, level: usize) -> Option<String> {
    let creator = record.creator.as_ref().map(|creator| {
        let number = creator.thread.0;
        let is_there = saved.threads.iter().any(|other| other.id == creator.thread);
        if is_there {
            number.to_string()
        } else {
            let title = on_one_line(&creator.title).unwrap_or_default();
            format!("{number} \u{201C}{title}\u{201D} (removed)")
        }
    });
    let parent = record.parent.filter(|_| level > 0);
    match (parent, creator) {
        (Some(parent), Some(creator)) => {
            Some(format!(" Under {}, started by {creator}.", parent.0))
        }
        (Some(parent), None) => Some(format!(" Under {}.", parent.0)),
        (None, Some(creator)) => Some(format!(" Started by {creator}.")),
        (None, None) => None,
    }
}

fn label_name(label: Label) -> &'static str {
    match label {
        Label::Permission => "Permission",
        Label::Question => "Question",
        Label::Message => "Message",
        Label::Failed => "Failed",
        Label::Decide => "Decide",
        Label::Check => "Check",
        Label::Reply => "Reply",
        Label::Stopped => "Stopped",
        Label::Waiting => "Waiting",
    }
}

fn standing(card: &Card) -> Option<String> {
    let column = match card.column {
        _ if card.is_sorting => "Being sorted",
        Column::Ready => "Ready",
        Column::Working => "Working",
        Column::NeedsYou => "Needs you",
        Column::Parked => "Parked",
        Column::Done => "Done",
    };
    let words: Vec<&str> = card.line.split_whitespace().collect();
    if words.is_empty() && card.column == Column::Working {
        return None;
    }
    let line = Some(words.join(" ")).filter(|line| !line.is_empty());
    let label = card.label.map(|label| format!(", {}", label_name(label)));
    let line = line.map(|line| format!(": {}", quoted(&line)));
    Some(format!(
        " {column}{}{}.",
        label.unwrap_or_default(),
        line.unwrap_or_default()
    ))
}

pub struct Shown {
    pub marks: HashMap<ThreadId, Mark>,
    pub cards: HashMap<ThreadId, Card>,
    pub caller: ThreadId,
}

struct Lines<'a, N> {
    saved: &'a Saved,
    shown: &'a Shown,
    name_of: N,
}

impl<N: Fn(&str) -> String> Lines<'_, N> {
    fn mark(&self, thread: ThreadId) -> Mark {
        self.shown.marks.get(&thread).copied().unwrap_or(Mark::None)
    }

    fn state(&self, record: &Record) -> String {
        let state = state(self.mark(record.id)).to_string();
        if record.standing != Standing::Waiting || state == WORKING {
            return state;
        }
        let after = record.task.iter().flat_map(|task| &task.after);
        let after = after.filter(|before| !before.is_done).map(|before| {
            let other = self
                .saved
                .threads
                .iter()
                .find(|other| other.id == before.thread);
            quoted(&other.map_or_else(|| before.title.clone(), title_of))
        });
        match after.collect::<Vec<_>>().as_slice() {
            [] => WAITING.to_string(),
            titles => format!("waiting for {}", joined(titles)),
        }
    }

    fn this(&self, thread: ThreadId) -> &'static str {
        if thread == self.shown.caller {
            " (this thread)"
        } else {
            ""
        }
    }

    fn of_main(&self) -> Option<String> {
        let mut threads = self.saved.threads.iter();
        let main = threads.find(|record| record.is_main)?;
        Some(format!(
            "{} {}{}: the main thread of Apparatus, which gives the tasks. {}. {}.",
            main.id.0,
            quoted(&title_of(main)),
            self.this(main.id),
            state(self.mark(main.id)),
            (self.name_of)(&main.harness),
        ))
    }

    fn of_tree(&self, tree: &Tree) -> Vec<String> {
        let group = tree.root().group;
        let group = self.saved.groups.iter().find(|own| Some(own.id) == group);
        let group = group.map(|group| format!(" Group \u{201C}{}\u{201D}.", group.name));
        let branches = tree.branches.iter();
        let line = |record: &Record, level| {
            let card = self.shown.cards.get(&record.id);
            let this = self.this(record.id);
            let aside = if record.aside { " Settled." } else { "" };
            format!(
                "{} \u{201C}{}\u{201D}{this}: {}.{} {}, {}.{}{}{aside}",
                record.id.0,
                title_of(record),
                self.state(record),
                card.and_then(standing).unwrap_or_default(),
                (self.name_of)(&record.harness),
                record.folder.display(),
                origin(self.saved, record, level).unwrap_or_default(),
                group.as_deref().unwrap_or_default(),
            )
        };
        branches
            .map(|branch| line(branch.record, branch.level))
            .collect()
    }
}

fn groups_of(saved: &Saved) -> Option<String> {
    let name = |group: &GroupRecord| {
        let name = quoted(&group.name);
        match (saved.is_group_empty(group.id), group.notes.is_empty()) {
            (true, true) => format!("{name} (no threads)"),
            (true, false) => format!("{name} (no threads, notes)"),
            (false, true) => name,
            (false, false) => format!("{name} (notes)"),
        }
    };
    let names: Vec<String> = saved.groups.iter().map(name).collect();
    (!names.is_empty()).then(|| format!("Groups: {}.", joined(&names)))
}

pub fn answer(
    saved: &Saved,
    shown: &Shown,
    name_of: impl Fn(&str) -> String,
    from: usize,
) -> Called {
    let lines = Lines {
        saved,
        shown,
        name_of,
    };
    let trees = saved.trees();
    let all: Vec<String> = trees.iter().flat_map(|tree| lines.of_tree(tree)).collect();
    let mut text = match all.len() {
        1 => "1 thread.".to_string(),
        count => format!("{count} threads."),
    };
    let mut room = LONGEST - ROOM_TO_GO_ON;
    for head in groups_of(saved).into_iter().chain(lines.of_main()) {
        room = room.saturating_sub(head.chars().count() + 1);
        text.push('\n');
        text.push_str(&head);
    }
    for (at, line) in all.iter().enumerate().skip(from) {
        let size = line.chars().count() + 1;
        if size > room {
            text.push_str(&format!("\nGo on with from {at}."));
            break;
        }
        room -= size;
        text.push('\n');
        text.push_str(line);
    }
    Called {
        text,
        failed: false,
        about: None,
        files: Vec::new(),
    }
}
