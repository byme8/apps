use std::path::PathBuf;

use gpui::{AppContext, Context, Window};

use super::{Caller, answer_on, choice, folder, on_one_line, place, refused};
use crate::harness::Harness;
use crate::server::harness_call::{About, Called, Wished};
use crate::store::record::Record;
use crate::store::threads::NewThread;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};
use crate::thread::opening::offer::Offer;
use crate::ui::pane::Opener;
use crate::ui::shell::Shell;
use crate::ui::sidebar::model;

const CLOSING: &str = "Harness is closing, so no thread was started.";
const BLANK: &str = "The prompt is empty, so no thread was started.";
const GONE: &str = "This thread is not in Harness any more, so no thread was started.";
const SO: &str = "so no thread was started";

#[derive(Default)]
struct LookedUp {
    folder: Option<Result<PathBuf, String>>,
    offer: Option<Offer>,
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
        place: wished.place.clone(),
    }
}

fn started(shown: &str) -> String {
    format!(
        "It works on its own and is shown {shown}. You are not told when it ends; a result comes only as a message, if the prompt asked for one."
    )
}

fn told(harness: &Harness, shown: &str) -> String {
    let started = started(shown);
    if harness.is_ready() {
        return started;
    }
    let name = &harness.name;
    format!(
        "{started} {name} is not ready on this computer, so the thread shows as failed and its prompt waits there."
    )
}

impl Shell {
    fn startable(
        &self,
        creator: ThreadId,
        wished: &Wished,
    ) -> Result<(&Record, &Harness, Place), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        if wished.prompt.trim().is_empty() {
            return Err(BLANK.to_string());
        }
        let record = self.store.thread(creator).ok_or(GONE)?;
        let wanted = wished.agent.as_deref().unwrap_or(&record.harness);
        let harness = choice::agent(&self.harnesses, wanted)?;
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
        cx: &Context<Self>,
    ) -> Result<Agreed, String> {
        let (record, harness, place) = self.startable(creator, wished)?;
        let folder = found.folder.unwrap_or_else(|| Ok(record.folder.clone()))?;
        let is_own = harness.id == record.harness;
        let present = self.present_options(creator, cx);
        let picked = choice::picks(wished, present, is_own, harness, found.offer.as_ref())?;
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
                ..Message::default()
            },
        };
        Ok(Agreed {
            new,
            told: told(harness, &place::shown(self.store.saved(), place, creator)),
        })
    }

    fn start_for(
        &mut self,
        creator: ThreadId,
        wished: &Wished,
        found: LookedUp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Called {
        let Agreed { new, told } = match self.agreed(creator, wished, found, cx) {
            Ok(agreed) => agreed,
            Err(why) => return refused(why),
        };
        let title = new.title.clone();
        let thread = self.store.start_thread(cx, new);
        self.open_thread(thread, Opener::Agent, window, cx);
        self.refresh(cx);
        Called {
            text: told,
            failed: false,
            about: Some(About { thread, title }),
        }
    }

    pub(super) fn create_called(
        &mut self,
        caller: Caller,
        wished: &Wished,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let wished = without_blanks(wished);
        let creator = caller.thread;
        let (record, harness, _) = match self.startable(creator, &wished) {
            Ok(startable) => startable,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let needs_offer = wished.model.is_some() || wished.effort.is_some();
        if wished.folder.is_none() && !needs_offer {
            let called = self.start_for(creator, &wished, LookedUp::default(), window, cx);
            return self.answer_call(caller, called);
        }
        let folders = self.store.saved().start_folders(&record.folder);
        let folders: Vec<PathBuf> = folders.into_iter().map(PathBuf::from).collect();
        let own = record.folder.clone();
        let agent = harness.id.clone();
        let conversations = self.store.conversations().clone();
        let connection = self.connection.clone();
        let given = wished.folder.clone();
        let finding = cx.background_spawn(async move {
            given.map_or(Ok(own), |given| folder::find(&given, &folders))
        });
        cx.spawn_in(window, async move |shell, cx| {
            let folder = finding.await;
            let reading = folder
                .as_ref()
                .ok()
                .filter(|_| needs_offer)
                .map(|folder| conversations.read_offer(&agent, folder));
            let offer = match reading {
                Some(reading) => reading.recv_async().await.ok().flatten(),
                None => None,
            };
            let found = LookedUp {
                folder: Some(folder),
                offer,
            };
            let called = shell.update_in(cx, |shell, window, cx| {
                shell.start_for(creator, &wished, found, window, cx)
            });
            if let Ok(called) = called {
                answer_on(connection.as_ref(), caller, called);
            }
        })
        .detach();
    }
}
