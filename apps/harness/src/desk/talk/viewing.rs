use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::Talk;
use super::drawing::{Compared, Drawing, at};
use crate::link::body::Body;
use crate::link::change::{Row, Shape};
use crate::thread::Thread;
use crate::thread::sub_agents::run::Run;
use crate::thread::transcript::Entry;
use crate::thread::transcript::changes::Changes;

pub struct View<'a> {
    pub entries: &'a [Entry],
    pub changes: &'a Changes,
    pub shape: &'a Arc<Shape>,
    pub bodies: &'a BTreeMap<u64, Arc<Body>>,
}

#[derive(Default)]
pub struct ShownRun {
    pub drawing: Drawing,
    asked: BTreeSet<Asked>,
}

type Asked = (String, bool);

pub type ShownRuns = BTreeMap<String, ShownRun>;

fn asked_in(thread: &Thread, run: &Run) -> BTreeSet<Asked> {
    let permissions = thread.permissions().all().iter();
    let permissions = permissions.map(|asked| (&asked.tool, true));
    let questions = thread.questions().all().iter();
    let questions = questions.map(|asking| (&asking.tool, false));
    let asked = permissions.chain(questions);
    let asked = asked.filter(|(tool, _)| run.holds(tool));
    asked.map(|(tool, is)| (tool.clone(), is)).collect()
}

impl Talk {
    pub fn keep_runs(&mut self, shown: &[String]) {
        self.runs.retain(|id, _| shown.contains(id));
        for id in shown {
            if !self.runs.contains_key(id) {
                self.runs.insert(id.clone(), ShownRun::default());
            }
        }
    }

    pub(super) fn redraw_asked(&mut self) {
        for (id, shown) in &mut self.runs {
            let Some(run) = self.thread.run(id) else {
                continue;
            };
            let asked = asked_in(&self.thread, run);
            for (tool, _) in asked.symmetric_difference(&shown.asked) {
                self.thread.redraw_in_run(id, tool);
            }
            shown.asked = asked;
        }
    }

    fn drawing_of(&self, sub_agent: Option<&str>) -> Option<&Drawing> {
        match sub_agent {
            Some(id) => self.runs.get(id).map(|shown| &shown.drawing),
            None => Some(&self.drawing),
        }
    }

    fn drawing_mut(&mut self, sub_agent: Option<&str>) -> Option<&mut Drawing> {
        match sub_agent {
            Some(id) => self.runs.get_mut(id).map(|shown| &mut shown.drawing),
            None => Some(&mut self.drawing),
        }
    }

    pub fn view(&self, sub_agent: Option<&str>) -> Option<View<'_>> {
        let drawing = self.drawing_of(sub_agent)?;
        Some(View {
            entries: self.entries_in(sub_agent)?,
            changes: drawing.changes(),
            shape: drawing.shape(),
            bodies: drawing.bodies(),
        })
    }

    pub fn entry_in(&self, sub_agent: Option<&str>, key: u64) -> Option<&Entry> {
        at(self.entries_in(sub_agent)?, key)
    }

    fn entries_in(&self, sub_agent: Option<&str>) -> Option<&[Entry]> {
        Some(match sub_agent {
            Some(id) => self.thread.run(id)?.entries(),
            None => self.thread.transcript().entries(),
        })
    }

    pub fn row_in(
        &self,
        sub_agent: Option<&str>,
        entry: &Entry,
        address: impl FnOnce() -> Option<String>,
    ) -> Row {
        let drawing = self.drawing_of(sub_agent).unwrap_or(&self.drawing);
        self.row(drawing, entry, address)
    }

    pub fn drawn_in(&self, sub_agent: Option<&str>, entry: u64) -> u64 {
        let drawing = self.drawing_of(sub_agent);
        drawing.map_or(0, |drawing| drawing.drawn(entry))
    }

    pub fn unfold_in(&mut self, sub_agent: Option<&str>, entry: u64) {
        if let Some(drawing) = self.drawing_mut(sub_agent) {
            drawing.unfold(entry);
        }
    }

    pub fn fold_in(&mut self, sub_agent: Option<&str>, entry: u64) {
        if let Some(drawing) = self.drawing_mut(sub_agent) {
            drawing.fold(entry);
        }
    }

    pub fn compared_in(&mut self, sub_agent: Option<&str>, compared: Compared) {
        if let Some(drawing) = self.drawing_mut(sub_agent) {
            drawing.compared(compared);
        }
    }
}
