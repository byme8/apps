use std::path::PathBuf;

use gpui::Context;

use super::{Caller, MOST_SHOWN, NOTHING_READ, and_more, answer_on, choice, folder, on_one_line};
use super::{joined, refused};
use crate::harness::Harness;
use crate::server::event::NamedValue;
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::ui::shell::Shell;

const GONE: &str = "This thread is not in Harness any more.";
const NO_MODELS: &str = "- Its models are not known until a thread has run with it.";

fn model_line(model: &NamedValue) -> String {
    let efforts = match model.efforts.as_deref() {
        None => String::new(),
        Some([]) => ", no efforts".to_string(),
        Some(efforts) => format!(", efforts {}", joined(efforts)),
    };
    let described = model.description.as_deref().and_then(on_one_line);
    let described = described.map_or_else(String::new, |text| format!(": {text}"));
    format!("- {} “{}”{efforts}{described}", model.value, model.name)
}

fn agent_lines(harness: &Harness, offer: Option<&Offer>, own: &Record) -> Vec<String> {
    let is_own = harness.id == own.harness;
    let mark = if is_own {
        " (the agent of this thread)"
    } else {
        ""
    };
    let mut lines = vec![format!("{} “{}”{mark}", harness.id, harness.name)];
    let models = choice::models(offer);
    if models.is_empty() {
        lines.push(NO_MODELS.to_string());
    }
    let shown = models.iter().take(MOST_SHOWN);
    lines.extend(shown.map(|model| model_line(model)));
    lines.extend(and_more(models.len()).map(|more| format!("- {more}")));
    lines
}

pub fn answer(agents: &[(Harness, Option<Offer>)], own: &Record, folders: &[PathBuf]) -> String {
    let mut lines = vec![match agents.len() {
        0 => "No agent is ready.".to_string(),
        1 => "1 agent is ready.".to_string(),
        many => format!("{many} agents are ready."),
    }];
    for (harness, offer) in agents {
        lines.extend(agent_lines(harness, offer.as_ref(), own));
    }
    lines.push("Threads can start in:".to_string());
    let mut starts = folder::lines(folders).into_iter();
    lines.extend(
        starts
            .next()
            .map(|own| format!("{own} (the folder of this thread)")),
    );
    lines.extend(starts);
    lines.join("\n")
}

impl Shell {
    fn asking(&self, caller: ThreadId) -> Result<&Record, &'static str> {
        if self.leaving.is_some() {
            return Err(NOTHING_READ);
        }
        self.store.thread(caller).ok_or(GONE)
    }

    fn agents_answer(&self, caller: ThreadId, agents: &[(Harness, Option<Offer>)]) -> Called {
        let own = match self.asking(caller) {
            Ok(own) => own,
            Err(why) => return refused(why),
        };
        let folders = self.store.saved().start_folders(&own.folder);
        let folders: Vec<PathBuf> = folders.into_iter().map(PathBuf::from).collect();
        Called {
            text: answer(agents, own, &folders),
            failed: false,
            about: None,
        }
    }

    pub(super) fn agents_called(&self, caller: Caller, cx: &mut Context<Self>) {
        let own = match self.asking(caller.thread) {
            Ok(own) => own,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let conversations = self.store.conversations();
        let ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let reading: Vec<_> = ready
            .map(|harness| {
                let offer = conversations.read_offer(&harness.id, &own.folder);
                (harness.clone(), offer)
            })
            .collect();
        let connection = self.connection.clone();
        cx.spawn(async move |shell, cx| {
            let mut agents = Vec::new();
            for (harness, offer) in reading {
                agents.push((harness, offer.recv_async().await.ok().flatten()));
            }
            let called = shell.update(cx, |shell, _| shell.agents_answer(caller.thread, &agents));
            if let Ok(called) = called {
                answer_on(connection.as_ref(), caller, called);
            }
        })
        .detach();
    }
}
