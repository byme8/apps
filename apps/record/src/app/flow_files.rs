use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::App;
use crate::flow::file::{self, Content, Problem, Stamp, file_name};
use crate::flow::{Filter, Flow, Link};
use crate::project::Track;

const CHECK_EVERY: Duration = Duration::from_millis(900);

#[derive(Default)]
enum State {
    #[default]
    Valid,
    Invalid(String),
    Missing,
}

#[derive(Default)]
pub(super) struct FlowFile {
    content: Option<Content>,
    state: State,
    stamp: Option<Stamp>,
    text: Option<String>,
}

impl FlowFile {
    fn check(&mut self, path: &Path) -> bool {
        self.look(path).unwrap_or_else(|problem| {
            self.stamp = None;
            self.text = None;
            self.state = match problem {
                Problem::Missing => State::Missing,
                Problem::Invalid(reason) => State::Invalid(reason),
            };
            false
        })
    }

    fn look(&mut self, path: &Path) -> Result<bool, Problem> {
        let stamp = file::stamp(path)?;
        if self.stamp == Some(stamp) {
            return Ok(false);
        }
        let text = file::read(path)?;
        self.stamp = Some(stamp);
        if self.text.as_deref() == Some(text.as_str()) {
            return Ok(false);
        }
        let parsed = file::parse(&text, path);
        self.text = Some(text);
        let is_valid = parsed.is_ok();
        self.state = match parsed {
            Ok(content) => {
                self.content = Some(content);
                State::Valid
            }
            Err(reason) => State::Invalid(reason),
        };
        Ok(is_valid)
    }

    pub fn written(content: Content, text: String) -> Self {
        Self {
            content: Some(content),
            text: Some(text),
            ..Self::default()
        }
    }

    pub fn name(&self) -> Option<&str> {
        Some(&self.content.as_ref()?.name)
    }

    pub fn is_missing(&self) -> bool {
        matches!(self.state, State::Missing)
    }

    pub fn problem(&self, path: &Path) -> Option<String> {
        let file = file_name(path);
        match &self.state {
            State::Valid => None,
            State::Invalid(reason) => Some(format!("{file} is not valid: {reason}")),
            State::Missing => Some(format!("{file} is missing.")),
        }
    }
}

#[derive(Default)]
pub(super) struct FlowFiles {
    entries: HashMap<PathBuf, FlowFile>,
    checked: Option<Instant>,
}

impl FlowFiles {
    pub fn get(&self, path: &Path) -> Option<&FlowFile> {
        self.entries.get(path)
    }

    pub fn put(&mut self, path: PathBuf, file: FlowFile) {
        self.entries.insert(path, file);
    }

    pub fn check(&mut self, path: &Path) -> bool {
        let file = self.entries.entry(path.to_path_buf()).or_default();
        file.check(path)
    }
}

impl App {
    pub(super) fn flow_path(&self, path: &Path) -> PathBuf {
        let path = self.project.resolve(path);
        std::path::absolute(&path).unwrap_or(path)
    }

    pub fn linked_file(&self, flow: &Flow) -> Option<PathBuf> {
        match &flow.link {
            Link::File { path } => Some(self.flow_path(path)),
            _ => None,
        }
    }

    pub fn linked_filters<'a>(&'a self, flow: &'a Flow) -> &'a [Filter] {
        match &flow.link {
            Link::Plain => &[],
            Link::Voice { filters } => filters,
            Link::File { path } => {
                let file = self.flow_files.get(&self.flow_path(path));
                let content = file.and_then(|file| file.content.as_ref());
                content.map_or(&[], |content| &content.filters)
            }
        }
    }

    pub fn flow_name(&self, flow: &Flow) -> String {
        match &flow.link {
            Link::Plain => "Plain".into(),
            Link::Voice { .. } => "Voice".into(),
            Link::File { path } => {
                let file = self.flow_files.get(&self.flow_path(path));
                let name = file.and_then(FlowFile::name).map(str::to_owned);
                name.unwrap_or_else(|| file_name(path))
            }
        }
    }

    pub fn flow_problem(&self, track: &Track) -> Option<String> {
        if track.flow.changes.is_some() {
            return None;
        }
        let path = self.linked_file(&track.flow)?;
        self.flow_files.get(&path)?.problem(&path)
    }

    pub fn is_flow_missing(&self, track: &Track) -> bool {
        let path = self.linked_file(&track.flow);
        path.and_then(|path| self.flow_files.get(&path))
            .is_some_and(FlowFile::is_missing)
    }

    pub(super) fn check_linked_files(&mut self) {
        for path in self.linked_files() {
            let is_known = self.flow_files.get(&path).is_some();
            if self.flow_files.check(&path) && is_known {
                self.status = format!("Reloaded {}", file_name(&path));
            }
        }
    }

    pub(super) fn tend_flow_files(&mut self) {
        let checked = self.flow_files.checked;
        let is_due = checked.is_none_or(|at| at.elapsed() >= CHECK_EVERY);
        let is_new = |path: &PathBuf| self.flow_files.get(path).is_none();
        if is_due || self.linked_files().iter().any(is_new) {
            self.check_linked_files();
        }
        if is_due {
            self.flow_files.checked = Some(Instant::now());
        }
    }

    fn linked_files(&self) -> Vec<PathBuf> {
        let tracks = self.project.tracks.iter();
        let mut paths: Vec<PathBuf> = tracks.filter_map(|t| self.linked_file(&t.flow)).collect();
        paths.sort();
        paths.dedup();
        paths
    }
}
