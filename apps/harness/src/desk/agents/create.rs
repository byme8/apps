use std::path::PathBuf;

use super::mode::Asked;
use super::{Caller, Looked, choice, folder, joined, on_one_line, place, refused};
use crate::desk::Desk;
use crate::harness::Harness;
use crate::list::model;
use crate::server::event::OptionValue;
use crate::server::harness_call::{About, Called, Wished};
use crate::store::record::Record;
use crate::store::standing::{Awaited, Task};
use crate::store::threads::NewThread;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::options::{MODE, MODEL};

const CLOSING: &str = "Harness is closing, so no thread was started.";
const BLANK: &str = "The prompt is empty, so no thread was started.";
const GONE: &str = "This thread is not in Harness any more, so no thread was started.";
const NOT_KNOWN: &str = "could not be read, so no thread was started. Try again in a moment, and tell the user when it stays so.";
const USE_GIVE_TASK: &str = "The main thread of Apparatus starts threads only as tasks, so no thread was started. Call give_task instead.";
const SO: &str = "so no thread was started";

#[derive(Default)]
pub(super) struct LookedUp {
    pub folder: Option<Result<PathBuf, String>>,
    pub offer: Option<Offer>,
}

struct Agreed {
    new: NewThread,
    told: String,
}

fn without_blanks(wished: &Wished) -> Wished {
    let given = |field: &Option<String>| field.clone().filter(|text| !text.trim().is_empty());
    Wished {
        prompt: wished.prompt.clone(),
        title: given(&wished.title),
        folder: given(&wished.folder),
        agent: given(&wished.agent),
        model: given(&wished.model),
        effort: given(&wished.effort),
        mode: given(&wished.mode),
        place: wished.place.clone(),
        how: wished.how,
        after: wished.after.clone(),
    }
}

fn needs_offer(wished: &Wished, is_own: bool) -> bool {
    !is_own || wished.model.is_some() || wished.effort.is_some() || wished.mode.is_some()
}

fn started(shown: &str) -> String {
    format!(
        "It works on its own and is shown {shown}. You are not told when it ends; a result comes only as a message, if the prompt asked for one."
    )
}

fn given(shown: &str) -> String {
    format!(
        "It works on its own and is shown {shown}. The user follows it on the board, so do not wait for it and do not ask it how far it is."
    )
}

fn waits(after: &[Awaited], shown: &str) -> String {
    let open = after.iter().filter(|before| !before.is_done);
    let open: Vec<_> = open
        .map(|before| format!("\u{201c}{}\u{201d} ({})", before.title, before.thread.0))
        .collect();
    format!(
        "It has not started and is shown {shown}. It starts by itself when the user has marked {} as done, so do not wait for it and do not start it another way.",
        joined(&open)
    )
}

fn told(harness: &Harness, shown: &str, task: Option<&Task>) -> String {
    let started = match task {
        Some(task) if !task.is_due() => return waits(&task.after, shown),
        Some(_) => given(shown),
        None => started(shown),
    };
    if harness.is_ready() {
        return started;
    }
    let name = &harness.name;
    format!(
        "{started} {name} is not ready on this computer, so the thread shows as failed and its prompt waits there."
    )
}

impl Desk {
    fn startable(
        &self,
        creator: ThreadId,
        wished: &Wished,
    ) -> Result<(&Record, &Harness, Place), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        let record = self.store.thread(creator).ok_or(GONE)?;
        if record.is_main && wished.how.is_none() {
            return Err(USE_GIVE_TASK.to_string());
        }
        if wished.prompt.trim().is_empty() {
            return Err(BLANK.to_string());
        }
        let wanted = wished.agent.as_deref().unwrap_or(&record.harness);
        let harness = choice::agent(&self.harnesses, wanted, &record.harness)?;
        let place = match &wished.place {
            Some(wished) => place::agreed(self.store.saved(), wished, SO)?,
            None => Place::Under(creator),
        };
        Ok((record, harness, place))
    }

    fn agreed(
        &self,
        creator: ThreadId,
        wished: &Wished,
        found: LookedUp,
    ) -> Result<Agreed, String> {
        let (record, harness, place) = self.startable(creator, wished)?;
        let folder = found.folder.unwrap_or_else(|| Ok(record.folder.clone()))?;
        let is_own = harness.id == record.harness;
        let offer = found.offer.as_ref();
        if offer.is_none() && needs_offer(wished, is_own) {
            let name = &harness.name;
            return Err(format!("The models and modes of {name} {NOT_KNOWN}"));
        }
        let present = if is_own {
            self.present_options(creator)
        } else {
            Picked::default()
        };
        let mut picked = choice::picks(wished, present, harness, offer)?;
        let asked = Asked {
            harness,
            offer,
            model: choice::chosen(&picked, MODEL),
            wished: wished.mode.as_deref(),
            is_own,
            is_task: wished.how.is_some(),
        };
        if !(is_own && harness.modes.is_empty()) {
            let mode = asked.agreed(&self.allowed(creator, &harness.id))?;
            let mode = OptionValue::Choice(mode.value.clone());
            picked.insert(MODE.to_string(), mode);
        }
        let task = match wished.how {
            Some(_) => Some(Task {
                after: self.awaited(&wished.after)?,
                forked_from: None,
            }),
            None => None,
        };
        let given = wished.title.as_deref().and_then(on_one_line);
        let has_given_title = given.is_some();
        let of_prompt = || {
            model::first_line(&wished.prompt)
                .as_deref()
                .and_then(on_one_line)
        };
        let title = given
            .or_else(of_prompt)
            .unwrap_or_else(|| model::UNTITLED.to_string());
        let sender = Sender {
            thread: record.id,
            title: model::title_of(record).to_string(),
        };
        let new = NewThread {
            harness: harness.id.clone(),
            folder,
            picked,
            title,
            has_given_title,
            place,
            first: Message {
                text: wished.prompt.clone(),
                from: Some(sender),
                how: wished.how,
                ..Message::default()
            },
            task,
        };
        let shown = place::shown(self.store.saved(), place, creator);
        let told = told(harness, &shown, new.task.as_ref());
        Ok(Agreed { new, told })
    }

    pub(super) fn start_asked(
        &mut self,
        creator: ThreadId,
        wished: &Wished,
        found: LookedUp,
    ) -> Called {
        let Agreed { new, told } = match self.agreed(creator, wished, found) {
            Ok(agreed) => agreed,
            Err(why) => return refused(why),
        };
        let title = new.title.clone();
        let thread = self.store.start_thread(new);
        if !self.waits(thread) {
            self.open_talk_for_agent(thread);
        }
        if wished.how.is_some() {
            self.has_given(creator, thread);
        }
        Called {
            text: told,
            failed: false,
            about: Some(About { thread, title }),
            files: Vec::new(),
        }
    }

    pub(super) fn create_called(&mut self, caller: Caller, wished: &Wished) {
        self.start_called(caller, without_blanks(wished));
    }

    pub(super) fn start_called(&mut self, caller: Caller, wished: Wished) {
        let creator = caller.thread;
        let (record, harness, _) = match self.startable(creator, &wished) {
            Ok(startable) => startable,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let needs_offer = needs_offer(&wished, harness.id == record.harness);
        if wished.folder.is_none() && !needs_offer {
            let called = self.start_asked(creator, &wished, LookedUp::default());
            return self.answer_call(caller, called);
        }
        let folders = folder::starts(self.store.saved(), record);
        let own = record.folder.clone();
        let agent = harness.id.clone();
        let conversations = self.store.conversations().clone();
        let given = wished.folder.clone();
        self.look(caller, move || {
            let folder = match given {
                Some(given) => folder::find(&given, &folders, &own),
                None => Ok(own),
            };
            let found = folder.as_ref().ok().filter(|_| needs_offer);
            let reading = found.map(|folder| conversations.read_offer(&agent, folder));
            let offer = reading.and_then(|reading| reading.recv().ok().flatten());
            Looked::Start {
                wished: Box::new(wished),
                folder,
                offer: offer.map(Box::new),
            }
        });
    }
}
