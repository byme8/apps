use super::cards::UNKNOWN_AGENT;
use super::moving::put;
use super::telling::state_of;
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::list::model::title_of;
use crate::store::record::{Record, Saved};
use crate::store::standing::{Awaited, PlacedBy, Standing, Task};
use crate::thread::ThreadId;
use crate::thread::context::task::Before;
use crate::thread::ending::line_of;

const PROMPT_REMOVED: &str = "Its prompt was removed";
const ALL_DONE: &str = "Starts when you press Start now";
const IN_EDIT: &str = "Starts when you have finished editing its prompt";
const NO_RESULT: &str = "so it has no result";

fn is_due(record: &Record) -> bool {
    record.standing == Standing::Waiting && record.task.as_ref().is_some_and(Task::is_due)
}

fn mark(saved: &mut Saved, thread: ThreadId) -> Vec<ThreadId> {
    let Some(done) = saved.threads.iter_mut().find(|record| record.id == thread) else {
        return Vec::new();
    };
    put(done, Standing::Done);
    let title = title_of(done).to_string();
    let mut due = Vec::new();
    for record in &mut saved.threads {
        let awaited = record.task.iter_mut().flat_map(|task| &mut task.after);
        let mut awaited = awaited.filter(|before| before.thread == thread && !before.is_done);
        let Some(before) = awaited.next() else {
            continue;
        };
        before.is_done = true;
        before.title.clone_from(&title);
        if !is_due(record) {
            continue;
        }
        if record.is_settled() {
            record.placing.placed_by = Some(PlacedBy::User);
        } else {
            due.push(record.id);
        }
    }
    due
}

fn and(titles: &[String]) -> String {
    match titles {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl Desk {
    pub(in crate::desk) fn waits(&self, thread: ThreadId) -> bool {
        let record = self.store.thread(thread);
        let has_standing = record.is_some_and(|record| record.standing == Standing::Waiting);
        has_standing && self.talks.get(&thread).is_none_or(|talk| talk.is_waiting())
    }

    pub(super) fn mark_done(&mut self, thread: ThreadId) {
        for due in self.store.change(|saved| mark(saved, thread)) {
            if self.starts_by_itself(due) {
                self.start_waiting(due);
            }
        }
    }

    fn starts_by_itself(&self, thread: ThreadId) -> bool {
        let record = self.store.thread(thread);
        let is_for_user =
            record.is_some_and(|record| record.placing.placed_by == Some(PlacedBy::User));
        !is_for_user || self.talks.get(&thread).is_some_and(Talk::edits_prompt)
    }

    pub(in crate::desk) fn due_tasks(&self) -> Vec<ThreadId> {
        let due = self.store.saved().threads.iter().filter(|record| {
            let is_for_user = record.placing.placed_by == Some(PlacedBy::User);
            is_due(record) && !record.is_settled() && !is_for_user
        });
        let due = due.filter(|record| !record.unsent.queue.is_empty());
        due.map(|record| record.id).collect()
    }

    pub(in crate::desk) fn start_waiting(&mut self, thread: ThreadId) {
        if self.leaving.is_some() || !self.waits(thread) {
            return;
        }
        self.save_unsent(thread);
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let is_unknown = self.is_unknown(record);
        let before = self.rows_before(record);
        if is_unknown {
            self.write_down(thread, |record| {
                record.place(Standing::Failed, UNKNOWN_AGENT.to_string());
            });
        }
        let Some(talk) = self.talk_mut(thread) else {
            if !is_unknown {
                self.write_down(thread, |record| record.halted = false);
                self.open_talk_for_agent(thread);
            }
            return;
        };
        if is_unknown {
            talk.end_waiting();
        } else {
            talk.thread.heed_before(before);
            talk.start();
        }
    }

    pub(in crate::desk) fn prompt_removed(&mut self, thread: ThreadId) {
        self.write_down(thread, |record| {
            if record.standing == Standing::Waiting {
                record.place(Standing::Stopped, PROMPT_REMOVED.to_string());
            }
        });
    }

    pub(in crate::desk) fn prompt_edited(&mut self, thread: ThreadId, is_open: bool) {
        self.write_down(thread, |record| {
            if record.standing == Standing::Waiting && (is_open || !is_due(record)) {
                record.placing.placed_by = is_open.then_some(PlacedBy::User);
            }
        });
    }

    pub(in crate::desk) fn keep_titles(&mut self, removed: &[ThreadId]) {
        let named = removed
            .iter()
            .filter_map(|thread| self.store.thread(*thread));
        let named: Vec<(ThreadId, String)> = named
            .filter(|record| record.task.is_some())
            .map(|record| (record.id, title_of(record).to_string()))
            .collect();
        if named.is_empty() {
            return;
        }
        self.store.change(|saved| {
            let tasks = saved.threads.iter_mut().flat_map(|record| &mut record.task);
            for before in tasks.flat_map(|task| &mut task.after) {
                if let Some((_, title)) = named.iter().find(|(thread, _)| *thread == before.thread)
                {
                    before.title.clone_from(title);
                }
            }
        });
    }

    pub(super) fn line_of_waiting(&self, record: &Record) -> String {
        let talk = self.talks.get(&record.id);
        if talk.is_some_and(Talk::starts_after_edit) {
            return IN_EDIT.to_string();
        }
        let (mut gone, mut titles) = (Vec::new(), Vec::new());
        for before in self.still_open(record) {
            match self.store.thread(before.thread) {
                None => gone.push(format!("{} was removed", before.title)),
                Some(other) if other.is_settled() => {
                    gone.push(format!("{} was settled", title_of(other)));
                }
                Some(other) => titles.push(title_of(other).to_string()),
            }
        }
        if gone.is_empty() && titles.is_empty() {
            return ALL_DONE.to_string();
        }
        if gone.is_empty() {
            return line_of(&format!("Starts after {}", and(&titles)));
        }
        if !titles.is_empty() {
            gone.push(format!("waits for {} too", and(&titles)));
        }
        line_of(&gone.join("; "))
    }

    fn still_open<'a>(&self, record: &'a Record) -> impl Iterator<Item = &'a Awaited> + use<'a> {
        let after = record.task.iter().flat_map(|task| &task.after);
        after.filter(|before| !before.is_done)
    }

    pub(in crate::desk) fn rows_before(&self, record: &Record) -> Vec<Before> {
        if record.has_talked {
            return Vec::new();
        }
        let after = record.task.iter().flat_map(|task| &task.after);
        after.map(|before| self.row_before(before)).collect()
    }

    fn row_before(&self, before: &Awaited) -> Before {
        let record = self.store.thread(before.thread);
        let card = record.and_then(|record| self.card(record));
        let now = card.map(|card| state_of(&card)).unwrap_or_default();
        let was_settled = record.is_some_and(Record::is_settled);
        let told = match (record, before.is_done) {
            (None, true) => "done, and removed since".to_string(),
            (None, false) => format!("removed before it was done, {NO_RESULT}"),
            (Some(_), false) if was_settled => format!("settled before it was done, {NO_RESULT}"),
            (Some(_), false) => format!("not done yet, {now}"),
            (Some(record), true) if was_settled => format!("done: {}", record.line),
            (Some(record), true) if record.standing == Standing::Done => now,
            (Some(_), true) => format!("was done, and now {now}"),
        };
        Before {
            thread: before.thread,
            title: record.map_or_else(
                || before.title.clone(),
                |record| title_of(record).to_string(),
            ),
            told,
            is_there: record.is_some(),
        }
    }
}
