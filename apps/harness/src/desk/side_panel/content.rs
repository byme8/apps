use std::path::{Component, Path};
use std::sync::Arc;

use super::name_of;
use super::pinned::PinnedPage;
use super::reading::Following;
use super::trail::{Step, What};
use crate::files::read::{Text, Unread};
use crate::link::around::side_panel::{SideShown, SideText, SideView};
use crate::link::change::Row;
use crate::link::shown::notes::compaction;
use crate::pages::open::follow::Found;
use crate::thread::transcript::{self, Entry};

const CUT: &str = "The file is long. Only its first 2 MB are shown.";
const LAST_VERSION: &str = "The file is gone. This is its last version.";
const NO_ENTRY: &str = "This part of the conversation is no longer there.";
const NO_SUMMARY: &str = "The agent did not give the compacted context.";

pub struct Content {
    pub step: u32,
    pub shown: SideShown,
    pub view: SideView,
    pub text: Option<SideText>,
    pub following: Option<Following>,
    pub page: Option<PinnedPage>,
    is_cut: bool,
    read_at: Option<u64>,
}

fn parts_of(path: &Path, folder: &Path) -> Vec<String> {
    let inside = path.strip_prefix(folder).ok();
    let top = inside.map_or_else(|| "/".to_string(), |_| name_of(folder));
    let rest = inside.unwrap_or(path).components();
    let rest = rest.filter(|part| *part != Component::RootDir);
    let rest = rest.map(|part| part.as_os_str().to_string_lossy().into_owned());
    std::iter::once(top).chain(rest).collect()
}

impl Content {
    pub fn new(step: &Step, folder: &Path) -> Self {
        let (shown, name) = match &step.what {
            What::Context { scope, entry } => {
                let shown = SideShown::Context {
                    scope: scope.clone(),
                    entry: *entry,
                    line: String::new(),
                };
                (shown, "the compacted context".to_string())
            }
            What::File { path } => {
                let shown = SideShown::File {
                    path: path.display().to_string(),
                    parts: parts_of(path, folder),
                };
                (shown, name_of(path))
            }
            What::Page { name } => {
                let shown = SideShown::Page {
                    name: name.0.clone(),
                    entry: None,
                    path: None,
                };
                (shown, name.0.clone())
            }
            What::Note { name } => {
                let shown = SideShown::Note {
                    name: name.0.clone(),
                    entry: None,
                    is_pinned: false,
                };
                (shown, name.0.clone())
            }
        };
        Self {
            step: step.number,
            shown,
            view: SideView::Waiting {
                text: format!("Opening {name}"),
            },
            text: None,
            following: None,
            page: None,
            is_cut: false,
            read_at: None,
        }
    }

    pub fn refuse(&mut self, text: String) {
        self.text = None;
        self.view = SideView::Refused { text };
    }

    pub(super) fn show(&mut self, text: &str, notes: Vec<String>, revision: u32) {
        let is_same = |shown: &SideText| shown.text.as_str() == text;
        if !self.text.as_ref().is_some_and(is_same) {
            let text = Arc::new(text.to_string());
            self.text = Some(SideText { revision, text });
        }
        self.view = SideView::Text { notes };
    }

    fn notes(&self, is_gone: bool) -> Vec<String> {
        let gone = is_gone.then_some(LAST_VERSION);
        let cut = self.is_cut.then_some(CUT);
        gone.into_iter().chain(cut).map(str::to_string).collect()
    }

    pub fn hear(&mut self, found: Found<Text>, revision: u32) {
        match found {
            Found::Read(read) => {
                self.is_cut = read.is_cut;
                self.show(&read.text, self.notes(false), revision);
            }
            Found::Gone if self.text.is_some() => {
                let notes = self.notes(true);
                self.view = SideView::Text { notes };
            }
            Found::Gone => {
                let name = match &self.shown {
                    SideShown::File { path, .. } => name_of(Path::new(path)),
                    SideShown::Context { .. } | SideShown::Page { .. } | SideShown::Note { .. } => {
                        return;
                    }
                };
                self.refuse(Unread::Missing.said(&name));
            }
            Found::Refused(why) => self.refuse(why),
        }
    }

    pub fn follow_entry(&mut self, entry: Option<&Entry>, revision: u32) {
        let Some(entry) = entry else {
            if self.text.is_none() {
                self.refuse(NO_ENTRY.into());
            }
            return;
        };
        if self.read_at.replace(entry.revision) == Some(entry.revision) {
            return;
        }
        let row = match &entry.content {
            transcript::Content::Text(text) => compaction(text),
            _ => None,
        };
        let Some(Row::Compaction { line: now, summary }) = row else {
            self.refuse(NO_ENTRY.into());
            return;
        };
        if let SideShown::Context { line, .. } = &mut self.shown {
            *line = now;
        }
        match summary {
            Some(summary) => self.show(&summary, Vec::new(), revision),
            None => self.refuse(NO_SUMMARY.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_begins_at_the_folder_or_at_the_top_of_the_disk() {
        let parts = |path: &str| parts_of(Path::new(path), Path::new("/w/nobs"));
        assert_eq!(parts("/w/nobs/src/list.rs"), ["nobs", "src", "list.rs"]);
        assert_eq!(parts("/tmp/log.txt"), ["/", "tmp", "log.txt"]);
    }
}
