#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::link::change::Run;
use crate::link::shown;
use crate::server::event::ToolKind;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::thread::transcript::{Content, Entry};

const SHORTEST: usize = 2;

pub fn folds(entry: &Entry, is_working: bool, is_asked: impl Fn(&str) -> bool) -> bool {
    tool(entry).is_some_and(|tool| {
        let goes_well = match tool.progress() {
            Progress::Done => true,
            Progress::Unfinished => is_working,
            _ => false,
        };
        goes_well && tool.thread.is_none() && tool.run.is_none() && !is_asked(&tool.id)
    })
}

pub fn of(entries: &[Entry], folds: impl Fn(&Entry) -> bool) -> impl Iterator<Item = Run> {
    let parts = entries.chunk_by(move |a, b| folds(a) && folds(b));
    let runs = parts.filter(|part| part.len() >= SHORTEST);
    runs.map(|run| {
        let Summary { text, kind } = Summary::of(run);
        Run {
            first: run.first().map_or(0, |entry| entry.key),
            last: run.last().map_or(0, |entry| entry.key),
            text,
            tool: shown::kind(kind),
        }
    })
}

fn tool(entry: &Entry) -> Option<&ToolCall> {
    match &entry.content {
        Content::Tool(tool) => Some(tool),
        Content::Text(_) | Content::Plan(_) | Content::Page(_) => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    Command,
    Read,
    Change,
    Search,
    Fetch,
    LookUp,
    Other,
}

impl Work {
    fn of(kind: ToolKind) -> Self {
        match kind {
            ToolKind::Execute => Self::Command,
            ToolKind::Read => Self::Read,
            ToolKind::Edit | ToolKind::Delete | ToolKind::Move => Self::Change,
            ToolKind::Search => Self::Search,
            ToolKind::Fetch => Self::Fetch,
            ToolKind::LookUp => Self::LookUp,
            ToolKind::Think
            | ToolKind::SwitchMode
            | ToolKind::Question
            | ToolKind::Thread
            | ToolKind::Other => Self::Other,
        }
    }

    fn text(self, tools: &[&ToolCall]) -> String {
        let (did, one, several) = match self {
            Self::Command => ("ran", "command", "commands"),
            Self::Read => ("read", "file", "files"),
            Self::Change => ("changed", "file", "files"),
            Self::Search => ("searched", "time", "times"),
            Self::Fetch => ("fetched", "page", "pages"),
            Self::LookUp => ("looked up", "time", "times"),
            Self::Other => ("used", "tool", "tools"),
        };
        let count = match self {
            Self::Read | Self::Change => files(tools),
            Self::Command | Self::Search | Self::Fetch | Self::LookUp | Self::Other => tools.len(),
        };
        let counted = if count == 1 { one } else { several };
        format!("{did} {count} {counted}")
    }
}

fn files(tools: &[&ToolCall]) -> usize {
    let mut paths: HashSet<&Path> = HashSet::new();
    let mut unnamed = 0;
    for tool in tools {
        let is_change_shown = tool.diffs().next().is_some();
        match tool.main_path() {
            None => unnamed += 1,
            Some(_) if is_change_shown => {
                paths.extend(tool.diffs().map(|diff| diff.path.as_path()));
            }
            Some(from) if tool.kind == ToolKind::Move => {
                paths.insert(from);
            }
            Some(_) => paths.extend(tool.paths.iter().map(PathBuf::as_path)),
        }
    }
    paths.len() + unnamed
}

struct Summary {
    text: String,
    kind: ToolKind,
}

impl Summary {
    fn of(run: &[Entry]) -> Self {
        let mut works: Vec<(Work, Vec<&ToolCall>)> = Vec::new();
        for tool in run.iter().filter_map(tool) {
            let work = Work::of(tool.kind);
            match works.iter_mut().find(|(known, _)| *known == work) {
                Some((_, tools)) => tools.push(tool),
                None => works.push((work, vec![tool])),
            }
        }
        let texts = works.iter().map(|(work, tools)| work.text(tools));
        Self {
            text: sentence(&texts.collect::<Vec<_>>()),
            kind: kind(&works),
        }
    }
}

fn kind(works: &[(Work, Vec<&ToolCall>)]) -> ToolKind {
    let [(work, tools)] = works else {
        return ToolKind::Other;
    };
    match tools.as_slice() {
        [first, rest @ ..] if rest.iter().all(|tool| tool.kind == first.kind) => first.kind,
        _ if *work == Work::Change => ToolKind::Edit,
        _ => ToolKind::Other,
    }
}

fn sentence(texts: &[String]) -> String {
    let joined = match texts {
        [before @ .., last] if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => texts.concat(),
    };
    let mut letters = joined.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}
