use std::time::{Duration, Instant};

use flume::{Receiver, Sender};

use crate::desk::showing::LEAVES;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;
use crate::desk::{Desk, Note, QuitBy};
use crate::thread::ThreadId;

const STOP_WAIT: Duration = Duration::from_secs(2);
const ADD_WAIT: Duration = Duration::from_millis(if cfg!(test) { 20_000 } else { 500 });

#[derive(Default)]
pub struct Leaving {
    by: Option<QuitBy>,
    left: Vec<Sender<()>>,
    is_waited: bool,
    is_done: bool,
}

impl Desk {
    pub(in crate::desk) fn has_left(&self) -> bool {
        self.leaving.as_ref().is_some_and(|leaving| leaving.is_done)
    }

    pub(super) fn is_leaving_by(&mut self, by: QuitBy) -> bool {
        let Some(leaving) = &mut self.leaving else {
            return false;
        };
        leaving.by = leaving.by.max(Some(by));
        true
    }

    pub(in crate::desk) fn leave(&mut self, left: Sender<()>) {
        self.start_leaving(None, Some(left));
    }

    pub(super) fn start_leaving(&mut self, by: Option<QuitBy>, left: Option<Sender<()>>) {
        if let Some(leaving) = &mut self.leaving {
            leaving.left.extend(left);
            return;
        }
        self.give_up_pages(LEAVES);
        self.leaving = Some(Leaving {
            by,
            left: left.into_iter().collect(),
            ..Leaving::default()
        });
        self.asked.clear();
        self.end_sharing();
        self.with_each_talk(Talk::hold);
        self.with_each_talk(Talk::stop);
        self.timers.set(Purpose::Finish, STOP_WAIT);
    }

    pub(in crate::desk) fn stop_waiting(&mut self) {
        if let Some(leaving) = &mut self.leaving {
            leaving.is_waited = true;
        }
    }

    pub(in crate::desk) fn leave_when_stopped(&mut self, notes: &Receiver<Note>) {
        let is_waited = self.leaving.as_ref().map(|leaving| leaving.is_waited);
        let is_busy = || self.talks.values().any(|talk| talk.thread.is_busy());
        if is_waited.is_some_and(|is_waited| is_waited || !is_busy()) && !self.has_left() {
            self.take_last(notes);
            self.finish();
        }
    }

    fn take_last(&mut self, notes: &Receiver<Note>) {
        let end = Instant::now() + ADD_WAIT;
        for note in notes.try_iter() {
            self.take_if_wanted(note);
        }
        self.hear_touched();
        self.mind_forks();
        while (self.forks.is_due() || self.talks.values().any(Talk::is_reading_in))
            && let Ok(note) = notes.recv_deadline(end)
        {
            self.take_if_wanted(note);
            self.hear_touched();
            self.mind_forks();
        }
    }

    fn take_if_wanted(&mut self, note: Note) {
        let is_wanted = match &note {
            Note::Intent { intent, .. } => intent.carries_work(),
            Note::Leave(_) | Note::Quit { .. } => true,
            Note::Bytes { .. } | Note::Copied { .. } | Note::Added { .. } => true,
            Note::Kept { thread, .. } => self.forks.awaits(*thread),
            _ => false,
        };
        if is_wanted {
            self.take(note);
        }
    }

    fn finish(&mut self) {
        self.store.stop_listening();
        self.hear_touched();
        self.follow_columns();
        let talks: Vec<ThreadId> = self.talks.keys().copied().collect();
        for thread in talks {
            self.save_now(thread);
        }
        self.remove_empty_threads();
        self.end_terminals();
        self.save_sharing_again();
        self.store.end();
        if let Some(connection) = self.connection.take() {
            connection.stop();
        }
        let Some(leaving) = &mut self.leaving else {
            return;
        };
        leaving.is_done = true;
        let by = leaving.by;
        for waiting in std::mem::take(&mut leaving.left) {
            let _ = waiting.send(());
        }
        if let Some(by) = by {
            self.host.quit(by);
        }
    }

    fn remove_empty_threads(&mut self) {
        let threads = self.store.saved().threads.iter();
        let empty = threads.filter(|record| !record.kept());
        let empty: Vec<ThreadId> = empty.map(|record| record.id).collect();
        for thread in empty {
            self.store.remove(thread);
        }
    }
}
