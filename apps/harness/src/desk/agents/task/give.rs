use crate::desk::Desk;
use crate::desk::agents::{Caller, joined, refused};
use crate::server::harness_call::{Wished, WishedPlace, WishedTask};
use crate::thread::ThreadId;

const CLOSING: &str = "Harness is closing, so no task was given.";
const GONE: &str = "This thread is not in Harness any more, so no task was given.";
const NOT_MAIN: &str = "Only the main thread of Apparatus gives tasks, so no task was given. Here create_thread starts a thread, and send_message writes to one.";
const BLANK: &str = "The prompt is empty, so no task was given.";
const NO_FOLDER: &str = "A new thread needs a folder, so no task was given. Name one of those that list_agents shows, or the thread that goes on.";

fn given(field: Option<&String>) -> Option<String> {
    field.filter(|text| !text.trim().is_empty()).cloned()
}

fn of_new(wished: &WishedTask) -> Vec<&'static str> {
    let fields = [
        ("folder", &wished.folder),
        ("group", &wished.group),
        ("title", &wished.title),
        ("agent", &wished.agent),
        ("model", &wished.model),
        ("effort", &wished.effort),
    ];
    let named = fields
        .into_iter()
        .filter(|(_, field)| given(field.as_ref()).is_some());
    named.map(|(name, _)| name).collect()
}

fn as_new(wished: &WishedTask) -> Wished {
    let group = given(wished.group.as_ref());
    Wished {
        prompt: wished.prompt.clone(),
        title: given(wished.title.as_ref()),
        folder: given(wished.folder.as_ref()),
        agent: given(wished.agent.as_ref()),
        model: given(wished.model.as_ref()),
        effort: given(wished.effort.as_ref()),
        mode: None,
        place: Some(WishedPlace {
            under: None,
            top: group.is_none(),
            group,
        }),
        how: Some(wished.how),
    }
}

impl Desk {
    fn taskable(&self, from: ThreadId, wished: &WishedTask) -> Result<(), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        let caller = self.store.thread(from).ok_or(GONE)?;
        if !caller.is_main {
            return Err(NOT_MAIN.to_string());
        }
        if wished.prompt.trim().is_empty() {
            return Err(BLANK.to_string());
        }
        let Some(thread) = wished.thread else {
            let folder = given(wished.folder.as_ref());
            return folder.map(|_| ()).ok_or_else(|| NO_FOLDER.to_string());
        };
        match of_new(wished).as_slice() {
            [] => Ok(()),
            named => Err(format!(
                "Only a new thread takes {}, so nothing was sent to thread {}. Leave that out, or leave out thread to start a new one.",
                joined(named),
                thread.0
            )),
        }
    }

    pub(in crate::desk::agents) fn give_called(&mut self, caller: Caller, wished: &WishedTask) {
        if let Err(why) = self.taskable(caller.thread, wished) {
            return self.answer_call(caller, refused(why));
        }
        match wished.thread {
            Some(thread) => self.send_as(caller, thread, &wished.prompt, Some(wished.how)),
            None => self.start_called(caller, as_new(wished)),
        }
    }
}
