use super::list::state_now;
use super::{Caller, Looked, NOTHING_READ, about, refused};
use crate::desk::Desk;
use crate::harness::names::Names;
use crate::server::harness_call::Called;
use crate::store::database::STOPPED_READING;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::context::told::told;
use crate::thread::transcript::Transcript;
use crate::thread::transcript::kept::Kept;

const USUAL_COUNT: usize = 10;

#[derive(Clone, Copy)]
pub struct Wanted {
    thread: ThreadId,
    position: Option<u64>,
    count: usize,
    from: usize,
}

impl Wanted {
    pub fn new(
        thread: ThreadId,
        position: Option<u64>,
        count: Option<usize>,
        from: Option<usize>,
    ) -> Self {
        Self {
            thread,
            position,
            count: count.unwrap_or(USUAL_COUNT),
            from: from.filter(|_| position.is_some()).unwrap_or(0),
        }
    }

    fn told(self, kept: Kept, harness: &str, names: &Names) -> String {
        let (mut transcript, _) = Transcript::kept(kept.last, kept.entries);
        transcript.speak_for(&harness.into());
        told(&transcript, self.position, self.count, self.from, names)
    }
}

impl Desk {
    fn readable(&self, thread: ThreadId) -> Result<&Record, String> {
        let number = thread.0;
        if self.leaving.is_some() {
            return Err(NOTHING_READ.to_string());
        }
        let record = self.store.thread(thread).ok_or_else(|| {
            format!("There is no thread {number}. list_threads shows all of them.")
        })?;
        if !record.started {
            return Err(format!("Thread {number} has not been started yet."));
        }
        Ok(record)
    }

    pub(super) fn read_answer(&self, thread: ThreadId, text: Result<String, String>) -> Called {
        let number = thread.0;
        let state = state_now(thread, self.mark_now(thread));
        match (self.readable(thread), text) {
            (Err(why), _) => refused(why),
            (Ok(_), Err(error)) => refused(format!(
                "The conversation of thread {number} cannot be read: {error}"
            )),
            (Ok(record), Ok(text)) => Called {
                text: std::iter::once(text)
                    .chain(state)
                    .collect::<Vec<_>>()
                    .join("\n\n"),
                failed: false,
                about: Some(about(record)),
                files: Vec::new(),
            },
        }
    }

    pub(super) fn read_called(&self, caller: Caller, wanted: Wanted) {
        let asked = wanted.thread;
        let record = match self.readable(asked) {
            Ok(record) => record,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let talk = self.talks.get(&asked);
        let Wanted {
            position,
            count,
            from,
            ..
        } = wanted;
        if let Some(text) = talk.and_then(|talk| talk.told(position, count, from)) {
            return self.answer_call(caller, self.read_answer(asked, Ok(text)));
        }
        let harness = record.harness.clone();
        let conversations = self.store.conversations();
        let reading = conversations.read(asked, &harness, &record.folder);
        let names = self.names.clone();
        self.look(caller, move || {
            let kept = reading.recv();
            let kept = kept.unwrap_or_else(|_| Err(STOPPED_READING.to_string()));
            let text = kept.map(|kept| wanted.told(kept, &harness, &names));
            Looked::Read { asked, text }
        });
    }
}
