use std::path::{Path, PathBuf};

use serde::Serialize;

use super::Desk;
use super::agents::{Caller, Looked};
use crate::server::event::FileDiff;
use crate::server::harness_call::Called;
use crate::symbols::compare::RunKey;
use crate::symbols::edit::{Change, Diff};
use crate::symbols::{Index, Place};

const MOST_SENT: usize = 8 * 1024 * 1024;

pub enum Asked {
    Outline { paths: Vec<String> },
    Read { address: String },
    Search { query: String },
    Uses { text: String, partial: bool },
}

pub enum Sources {
    Indexed {
        folder: PathBuf,
        paths: Vec<PathBuf>,
    },
    Files {
        folder: PathBuf,
    },
    Keep {
        folder: PathBuf,
        run: String,
    },
    Compare {
        run: String,
    },
}

pub enum Wanted {
    Plan,
    Write { approved: Vec<PathBuf> },
}

fn sent(diffs: Vec<Diff>) -> Option<Vec<FileDiff>> {
    let long = |diff: &Diff| diff.old.as_ref().map_or(0, String::len) + diff.new.len();
    let fits = diffs.iter().map(long).sum::<usize>() <= MOST_SENT;
    fits.then(|| {
        let diffs = diffs.into_iter();
        let shown = diffs.map(|Diff { full, old, new, .. }| FileDiff {
            path: full,
            old,
            new,
        });
        shown.collect()
    })
}

fn planned(index: &Index, folder: &Path, changes: &[Change]) -> Result<Vec<FileDiff>, String> {
    sent(index.plan_edit(folder, changes)?).ok_or_else(|| {
        "Nothing was written. The files of this edit are too large to show at once. Split it into \
         edits of fewer files."
            .to_string()
    })
}

fn edited(index: &Index, folder: &Path, changes: &[Change], wanted: &Wanted) -> Called {
    let answer = match wanted {
        Wanted::Plan => planned(index, folder, changes).map(|files| (String::new(), files, false)),
        Wanted::Write { approved } => index
            .edit(folder, changes, approved)
            .map(|done| (done.text, sent(done.files).unwrap_or_default(), done.failed)),
    };
    match answer {
        Ok((text, files, failed)) => Called {
            text,
            failed,
            about: None,
            files,
        },
        Err(problem) => Called::failed(&problem),
    }
}

fn told(answer: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(answer).map_err(|error| error.to_string())
}

fn answered(index: &Index, caller: Caller, asked: Sources) -> Result<String, String> {
    let key = |run| RunKey {
        thread: caller.thread.0,
        session: caller.run,
        run,
    };
    match asked {
        Sources::Indexed { folder, paths } => told(&index.indexed(&folder, &paths)?),
        Sources::Files { folder } => told(&index.sources(&folder)?),
        Sources::Keep { folder, run } => {
            index.keep(&folder, key(run))?;
            Ok(String::new())
        }
        Sources::Compare { run } => told(&index.compare(&key(run))?),
    }
}

impl Desk {
    pub(super) fn sources_called(&self, caller: Caller, asked: Sources) {
        let index = self.symbols.clone();
        self.look(caller, move || {
            Looked::Symbols(answered(&index, caller, asked))
        });
    }

    pub(super) fn edit_called(
        &self,
        caller: Caller,
        folder: PathBuf,
        changes: Vec<Change>,
        wanted: Wanted,
    ) {
        let index = self.symbols.clone();
        self.look(caller, move || {
            Looked::Edited(edited(&index, &folder, &changes, &wanted))
        });
    }

    pub(super) fn symbols_called(
        &self,
        caller: Caller,
        place: Place,
        asked: Asked,
        from: Option<usize>,
    ) {
        let index = self.symbols.clone();
        let from = from.unwrap_or(0);
        self.look(caller, move || {
            Looked::Symbols(match asked {
                Asked::Outline { paths } => index.outline(&place, &paths, from),
                Asked::Read { address } => index.read(&place, &address, from),
                Asked::Search { query } => index.search(&place, &query, from),
                Asked::Uses { text, partial } => index.uses(&place, &text, partial, from),
            })
        });
    }
}
