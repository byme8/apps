use gpui::{AppContext, Context};

use super::list::state_now;
use super::{Caller, NOTHING_READ, about, answer_on, refused};
use crate::harness::names::Names;
use crate::server::harness_call::Called;
use crate::store::database::STOPPED_READING;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::context::told::told;
use crate::thread::transcript::Transcript;
use crate::thread::transcript::kept::Kept;
use crate::ui::shell::Shell;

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

impl Shell {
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

    fn read_answer(
        &self,
        thread: ThreadId,
        text: Result<String, String>,
        cx: &Context<Self>,
    ) -> Called {
        let number = thread.0;
        let mark = self.marks(cx).get(&thread).copied();
        let state = mark.and_then(|mark| state_now(thread, mark));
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
            },
        }
    }

    pub(super) fn read_called(&self, caller: Caller, wanted: Wanted, cx: &mut Context<Self>) {
        let asked = wanted.thread;
        let record = match self.readable(asked) {
            Ok(record) => record,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let pane = self.panes.get(&asked).map(|pane| pane.read(cx));
        let Wanted {
            position,
            count,
            from,
            ..
        } = wanted;
        if let Some(text) = pane.and_then(|pane| pane.told(position, count, from)) {
            return self.answer_call(caller, self.read_answer(asked, Ok(text), cx));
        }
        let harness = record.harness.clone();
        let conversations = self.store.conversations();
        let reading = conversations.read(asked, &harness, &record.folder);
        let names = self.names.borrow().clone();
        let connection = self.connection.clone();
        let telling = cx.background_spawn(async move {
            let kept = reading.recv_async().await;
            let kept = kept.unwrap_or_else(|_| Err(STOPPED_READING.to_string()));
            kept.map(|kept| wanted.told(kept, &harness, &names))
        });
        cx.spawn(async move |shell, cx| {
            let text = telling.await;
            let called = shell.update(cx, |shell, cx| shell.read_answer(asked, text, cx));
            if let Ok(called) = called {
                answer_on(connection.as_ref(), caller, called);
            }
        })
        .detach();
    }
}
