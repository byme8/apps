use super::{Caller, about, place, refused, title_of};
use crate::desk::Desk;
use crate::desk::talk::Fate;
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::store::standing::Standing;
use crate::thread::ThreadId;
use crate::thread::message::{How, Message, Sender};

const CLOSING: &str = "Harness is closing, so nothing was sent.";
const GONE: &str = "This thread is not in Harness any more, so nothing was sent.";
const BLANK: &str = "The message is empty, so nothing was sent.";
const ITSELF: &str = "That is this thread, so nothing was sent.";
const BACK: &str = " It was settled and is in the list again.";
const TASK: &str =
    " That thread is a task now, and the user follows it on the board, so do not wait for it.";
const ONCE: &str = " Do not send it again.";

fn told(fate: Fate, was_settled: bool) -> String {
    let (said, has_to_wait) = match fate {
        Fate::Starts => ("A turn starts there with it.", false),
        Fate::Steered { is_asked: false } => {
            ("It was given to the turn that is running there.", false)
        }
        Fate::Steered { is_asked: true } => (
            "It was given to the turn that is running there, which waits for the user. It is read after the user has answered.",
            false,
        ),
        Fate::Later => (
            "Other work comes first there. It goes out by itself after that.",
            false,
        ),
        Fate::Waits => (
            "That task has not started: it waits for other tasks or for the user. It goes out behind its prompt when the task starts.",
            true,
        ),
        Fate::Held => (
            "It waits for the user: messages there are held until the user sends them.",
            true,
        ),
        Fate::Halted => (
            "It waits for the user, who pressed Stop there. It goes out when the user goes on in that thread.",
            true,
        ),
        Fate::Failed => (
            "It waits for the user: that thread has failed. It goes out when the user presses Retry there.",
            true,
        ),
        Fate::Unreadable => (
            "It waits for the user: the conversation there cannot be read. It goes out when the user presses Retry there.",
            true,
        ),
        Fate::Unknown => (
            "It waits for the user: this Harness does not know the agent of that thread.",
            true,
        ),
    };
    let once = if has_to_wait { ONCE } else { "" };
    let back = if was_settled { BACK } else { "" };
    format!("{said}{back}{once}")
}

impl Desk {
    fn addressed(
        &self,
        from: ThreadId,
        to: ThreadId,
        text: &str,
    ) -> Result<(Sender, &Record), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        let caller = self.store.thread(from).ok_or(GONE)?;
        if text.trim().is_empty() {
            return Err(BLANK.to_string());
        }
        if from == to {
            return Err(ITSELF.to_string());
        }
        let number = to.0;
        let target = self.store.thread(to).ok_or_else(|| {
            format!(
                "There is no thread {number}, so nothing was sent. list_threads shows all of them."
            )
        })?;
        if !target.started {
            return Err(format!(
                "Thread {number} has not been started yet, so nothing was sent."
            ));
        }
        if target.is_main {
            return Err(format!(
                "{} A task tells where it stands with report.",
                place::is_main(to, "so nothing was sent")
            ));
        }
        let sender = Sender {
            thread: from,
            title: title_of(caller),
        };
        Ok((sender, target))
    }

    pub(in crate::desk) fn fate_in(&self, target: &Record) -> Fate {
        if self.is_unknown(target) {
            return Fate::Unknown;
        }
        if let Some(talk) = self.talks.get(&target.id) {
            return talk.fate();
        }
        if target.standing == Standing::Waiting {
            Fate::Waits
        } else if target.halted {
            Fate::Halted
        } else if target.mode_due.is_none() && target.unsent.queue.is_empty() {
            Fate::Starts
        } else {
            Fate::Held
        }
    }

    pub(in crate::desk) fn go_on_in(&mut self, to: ThreadId, fate: Fate) {
        match self.talk_mut(to) {
            Some(talk) => talk.go_on_with_queue(fate),
            None if fate == Fate::Starts => {
                self.open_talk_for_agent(to);
            }
            None => {}
        }
    }

    pub(in crate::desk) fn store_message(&mut self, to: ThreadId, message: Message, fate: Fate) {
        self.stirred(to);
        if let Some(talk) = self.talk_mut(to) {
            talk.take_in(message, fate);
            self.save_unsent(to);
            return;
        }
        self.store.edit(to, |record| {
            let mut unsent = record.unsent.clone();
            unsent.ids.resize(unsent.queue.len(), None);
            unsent.queue.push(message);
            unsent.ids.push(None);
            record.unsent = unsent;
        });
    }

    pub(super) fn send_called(&mut self, caller: Caller, to: ThreadId, text: &str) {
        self.send_as(caller, to, text, None);
    }

    pub(super) fn send_as(&mut self, caller: Caller, to: ThreadId, text: &str, how: Option<How>) {
        let (sender, target) = match self.addressed(caller.thread, to, text) {
            Ok(addressed) => addressed,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let fate = self.fate_in(target);
        let task = if how.is_some() { TASK } else { "" };
        let called = Called {
            text: format!("{}{task}", told(fate, target.is_settled())),
            failed: false,
            about: Some(about(target)),
            files: Vec::new(),
        };
        let message = Message {
            text: text.to_string(),
            from: Some(sender),
            how,
            ..Message::default()
        };
        if how.is_some() {
            self.write_down(to, |record| {
                record.task.get_or_insert_default();
            });
            self.has_given(caller.thread, to);
        }
        self.deliver(caller, to, message, fate, called);
    }

    pub(super) fn run_ended(
        &mut self,
        caller: Caller,
        run: Option<&str>,
        name: &str,
        report: String,
    ) {
        let to = caller.thread;
        let found = self.store.thread(to).filter(|_| self.leaving.is_none());
        let Some(target) = found else {
            return self.answer_call(caller, refused(GONE.to_string()));
        };
        let fate = self.fate_in(target);
        let called = Called {
            text: told(fate, target.is_settled()),
            failed: false,
            about: None,
            files: Vec::new(),
        };
        let message = Message {
            text: report,
            from: Some(run.map_or_else(|| Sender::of_work(name), |_| Sender::of_run(name))),
            ..Message::default()
        };
        if let Some(run) = run {
            self.with_thread(to, |talk| talk.thread.keep_promise(run));
        }
        self.deliver(caller, to, message, fate, called);
    }

    fn deliver(
        &mut self,
        caller: Caller,
        to: ThreadId,
        message: Message,
        fate: Fate,
        called: Called,
    ) {
        self.store_message(to, message, fate);
        self.answer_call(caller, called);
        self.go_on_in(to, fate);
    }
}
