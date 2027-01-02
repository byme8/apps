use std::path::PathBuf;
use std::sync::Arc;

use super::model::Mark;
use super::naming::{first_line, title_of};
use crate::harness::Harness;
use crate::store::record::Record;
use crate::thread::ThreadId;

#[derive(Clone, Debug)]
pub struct Row {
    pub id: ThreadId,
    pub title: Arc<str>,
    pub home: PathBuf,
    pub folder: Option<Arc<str>>,
    pub group: Option<Arc<str>>,
    pub agent: Arc<str>,
    pub used: u64,
    pub is_draft: bool,
    pub mark: Mark,
    pub unavailable: Option<Arc<str>>,
    pub has_session: bool,
    pub has_unsent: bool,
    pub level: usize,
    pub folded: bool,
    pub below: usize,
    pub mark_below: Mark,
    pub others_below: usize,
    pub parent: Option<ThreadId>,
    pub settles_below: bool,
}

impl Row {
    pub fn asks_before_removal(&self) -> bool {
        self.others_below > 0 || self.has_unsent || self.mark.is_active()
    }

    pub fn can_settle(&self) -> bool {
        !self.is_draft && !self.mark.is_active()
    }
}

pub fn unavailable(record: &Record) -> String {
    let id = &record.harness;
    format!("This version of Harness does not know the agent {id}.")
}

pub fn row(
    record: &Record,
    folder: Option<Arc<str>>,
    harnesses: &[Harness],
    marks: &dyn Fn(ThreadId) -> Mark,
) -> Row {
    let seen = if record.unseen {
        Mark::Finished
    } else {
        Mark::None
    };
    let agent = harnesses.iter().find(|h| h.id == record.harness);
    let known = harnesses.is_empty() || agent.is_some();
    let is_named = record.started || record.has_given_title;
    let begun = first_line(&record.unsent.text).filter(|_| !is_named);
    Row {
        id: record.id,
        title: begun.map_or_else(|| title_of(record), Arc::from),
        home: record.folder.clone(),
        folder,
        group: None,
        agent: agent.map_or(&record.harness, |h| &h.name).clone().into(),
        used: record.used,
        is_draft: !record.started,
        mark: marks(record.id).max(seen),
        unavailable: (!known).then(|| unavailable(record).into()),
        has_session: record.session.is_some(),
        has_unsent: !record.unsent.is_empty(),
        level: 0,
        folded: record.folded,
        below: 0,
        mark_below: Mark::None,
        others_below: 0,
        parent: None,
        settles_below: false,
    }
}
