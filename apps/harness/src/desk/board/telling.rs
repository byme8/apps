use super::cards::{Card, Column, Label};
use crate::desk::Desk;
use crate::list::model::title_of;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::context::told_tasks::TaskNow;

const WORKING: &str = "working";
const SETTLED: &str = "settled";

fn name_of(card: &Card) -> &'static str {
    match (card.label, card.column) {
        _ if card.is_sorting => "reply",
        (Some(Label::Permission), _) => "permission",
        (Some(Label::Question), _) => "question",
        (Some(Label::Message), _) => "message",
        (Some(Label::Failed), _) => "failed",
        (Some(Label::Decide), _) => "decide",
        (Some(Label::Check), _) => "check",
        (Some(Label::Stopped), _) => "stopped",
        (Some(Label::Waiting), _) => "waiting",
        (Some(Label::Reply), _) | (None, Column::NeedsYou) => "reply",
        (None, Column::Ready) => "ready",
        (None, Column::Working) => WORKING,
        (None, Column::Parked) => "parked",
        (None, Column::Done) => "done",
    }
}

pub(super) fn state_of(card: &Card) -> String {
    let name = name_of(card);
    if card.line.trim().is_empty() {
        name.to_string()
    } else {
        format!("{name}: {}", card.line)
    }
}

impl Desk {
    fn task_now(&self, record: &Record) -> TaskNow {
        let state = if record.is_settled() {
            SETTLED.to_string()
        } else {
            let card = self.card(record);
            card.map_or_else(|| WORKING.to_string(), |card| state_of(&card))
        };
        TaskNow {
            thread: record.id,
            title: title_of(record).to_string(),
            state: match self.forked_from(record) {
                Some(origin) => format!("{state}; forked from \u{201C}{origin}\u{201D}"),
                None => state,
            },
        }
    }

    pub(in crate::desk) fn mind_told(&mut self) {
        let apparatus = self.store.saved().apparatus;
        let Some(main) = apparatus.main.filter(|main| self.talks.contains_key(main)) else {
            return;
        };
        let is_told = apparatus.is_on && self.store.is_listed();
        let present = is_told.then(|| {
            let records = self.store.saved().threads.iter();
            let tasks = records.filter(|record| record.task.is_some());
            tasks.map(|record| self.task_now(record)).collect()
        });
        if let Some(talk) = self.talks.get_mut(&main) {
            talk.thread.heed_tasks(present);
        }
    }

    pub(in crate::desk) fn has_given(&mut self, main: ThreadId, task: ThreadId) {
        let Some(record) = self.store.thread(task) else {
            return;
        };
        let title = title_of(record).to_string();
        let card = self.card(record).filter(|_| self.waits(task));
        let state = card.map_or_else(|| WORKING.to_string(), |card| state_of(&card));
        self.with_thread(main, |talk| talk.thread.has_given(task, &title, &state));
    }
}
