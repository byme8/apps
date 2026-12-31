pub mod run;

use std::path::{Path, PathBuf};

use super::ThreadId;
use super::message::ImageFile;
use crate::server::event::{FileDiff, ToolContent, ToolInput, ToolKind, ToolPatch, ToolStatus};
use run::WorkerRun;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Unfinished,
    Done,
    Declined,
    Rejected,
    Withdrawn,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    pub title: String,
    pub kind: ToolKind,
    pub content: Vec<ToolContent>,
    pub paths: Vec<PathBuf>,
    pub input: Vec<ToolInput>,
    pub thread: Option<ThreadId>,
    pub images: Vec<ImageFile>,
    pub run: Option<Box<WorkerRun>>,
    progress: Progress,
}

impl ToolCall {
    pub fn new(patch: ToolPatch) -> Self {
        let mut call = Self {
            id: patch.id.clone(),
            title: String::new(),
            kind: ToolKind::default(),
            content: Vec::new(),
            paths: Vec::new(),
            input: Vec::new(),
            thread: None,
            images: Vec::new(),
            run: None,
            progress: Progress::Unfinished,
        };
        call.merge(patch);
        call
    }

    pub fn at(self, progress: Progress) -> Self {
        Self { progress, ..self }
    }

    pub fn merge(&mut self, patch: ToolPatch) {
        if let Some(title) = patch.title {
            self.title = title;
        }
        if let Some(kind) = patch.kind {
            self.kind = kind;
        }
        if let Some(content) = patch.content {
            self.content = content;
        }
        if let Some(paths) = patch.paths {
            self.paths = paths;
        }
        if let Some(input) = patch.input {
            self.input = input;
        }
        if let Some(kept) = patch.kept {
            self.images = kept;
        }
        match (&mut self.run, patch.run) {
            (Some(run), Some(patch)) => run.merge(*patch),
            (run @ None, Some(patch)) => *run = Some(Box::new(WorkerRun::new(*patch))),
            (_, None) => {}
        }
        self.thread = patch.thread.or(self.thread);
        match patch.status {
            Some(ToolStatus::Completed) => self.progress = Progress::Done,
            _ if self.progress == Progress::Cancelled => {}
            Some(ToolStatus::Declined) => self.progress = Progress::Declined,
            Some(ToolStatus::Rejected) => self.progress = Progress::Rejected,
            Some(ToolStatus::Withdrawn) => self.progress = Progress::Withdrawn,
            Some(ToolStatus::Failed) => self.progress = Progress::Failed,
            Some(ToolStatus::Pending | ToolStatus::InProgress) => {
                self.progress = Progress::Unfinished;
            }
            None => {}
        }
    }

    pub fn cancel(&mut self) -> bool {
        let unfinished = self.progress == Progress::Unfinished;
        if unfinished {
            self.progress = Progress::Cancelled;
            self.lose_run();
        }
        unfinished
    }

    pub fn lose_run(&mut self) {
        if let Some(run) = &mut self.run {
            run.lose();
        }
    }

    pub fn forget_old_script(&mut self, now: u64) -> bool {
        let mut is_dated = false;
        let is_forgotten = self
            .run
            .as_mut()
            .is_some_and(|run| run.forget_old_script(now));
        let has_ended = self.progress != Progress::Unfinished;
        if has_ended && let Some(run) = &mut self.run {
            is_dated = run.date_unstarted(now);
        }
        if is_forgotten {
            self.input
                .retain(|input| !matches!(input, ToolInput::Command(_)));
        }
        is_forgotten || is_dated
    }

    pub fn progress(&self) -> Progress {
        self.progress
    }

    pub fn linked_thread(&self) -> Option<ThreadId> {
        self.thread.filter(|_| self.progress == Progress::Done)
    }

    pub fn command(&self) -> Option<&str> {
        self.input.iter().find_map(|input| match input {
            ToolInput::Command(command) => Some(command.as_str()),
            ToolInput::Fields(_) => None,
        })
    }

    pub fn fields(&self) -> Option<&str> {
        self.input.iter().find_map(|input| match input {
            ToolInput::Fields(fields) => Some(fields.as_str()),
            ToolInput::Command(_) => None,
        })
    }

    pub fn diffs(&self) -> impl Iterator<Item = &FileDiff> {
        let files = self.run.iter().flat_map(|run| run.files());
        self.own_diffs()
            .chain(files.filter_map(|file| file.diff.as_ref()))
    }

    fn own_diffs(&self) -> impl Iterator<Item = &FileDiff> {
        self.content.iter().filter_map(|content| match content {
            ToolContent::Diff(diff) => Some(diff),
            ToolContent::Text(_) | ToolContent::Other(_) => None,
        })
    }

    pub fn main_path(&self) -> Option<&Path> {
        let changed = self.own_diffs().next().map(|diff| diff.path.as_path());
        changed.or(self.paths.first().map(PathBuf::as_path))
    }

    pub fn creates_file(&self) -> bool {
        let mut diffs = self.own_diffs().peekable();
        diffs.peek().is_some() && diffs.all(|diff| diff.old.is_none())
    }
}
