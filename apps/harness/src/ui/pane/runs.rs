#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::server::event::ToolKind;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::thread::transcript::{Content, Entry};

const SHORTEST: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Alone,
    Head { end: usize, open: bool },
    Inside,
    Hidden,
}

impl Place {
    pub fn in_run(at: usize, run: &Range<usize>, open: bool) -> Self {
        if at == run.start {
            Self::Head { end: run.end, open }
        } else if open {
            Self::Inside
        } else {
            Self::Hidden
        }
    }
}

pub fn of(entries: &[Entry], is_asked: impl Fn(&str) -> bool) -> Vec<Range<usize>> {
    let folds = |entry: &Entry| {
        tool(entry).is_some_and(|tool| {
            let is_done = tool.progress() == Progress::Done;
            is_done && tool.thread.is_none() && !is_asked(&tool.id)
        })
    };
    let mut start = 0;
    let mut runs = Vec::new();
    for part in entries.chunk_by(|a, b| folds(a) && folds(b)) {
        let end = start + part.len();
        if part.len() >= SHORTEST {
            runs.push(start..end);
        }
        start = end;
    }
    runs
}

fn tool(entry: &Entry) -> Option<&ToolCall> {
    match &entry.content {
        Content::Tool(tool) => Some(tool),
        Content::Text(_) | Content::Plan(_) => None,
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

pub struct Summary {
    pub text: String,
    pub kind: ToolKind,
}

impl Summary {
    pub fn of(run: &[Entry]) -> Self {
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
