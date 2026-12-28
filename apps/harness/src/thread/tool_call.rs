use std::path::{Path, PathBuf};

use super::ThreadId;
use super::message::ImageFile;
use crate::server::event::{FileDiff, ToolContent, ToolInput, ToolKind, ToolPatch, ToolStatus};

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
        }
        unfinished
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
        self.content.iter().filter_map(|content| match content {
            ToolContent::Diff(diff) => Some(diff),
            ToolContent::Text(_) | ToolContent::Other(_) => None,
        })
    }

    pub fn main_path(&self) -> Option<&Path> {
        let changed = self.diffs().next().map(|diff| diff.path.as_path());
        changed.or(self.paths.first().map(PathBuf::as_path))
    }

    pub fn creates_file(&self) -> bool {
        let mut diffs = self.diffs().peekable();
        diffs.peek().is_some() && diffs.all(|diff| diff.old.is_none())
    }
}
