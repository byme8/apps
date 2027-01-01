use std::path::PathBuf;

use super::mode::Allowed;
use super::{Caller, Looked, MOST_SHOWN, NOTHING_READ, and_more, choice, folder, on_one_line};
use super::{joined, mode, refused};
use crate::desk::Desk;
use crate::harness::Harness;
use crate::server::event::NamedValue;
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;

const GONE: &str = "This thread is not in Harness any more.";
const NO_MODELS: &str = "- Its models and modes could not be read yet.";

struct Ready {
    harness: Harness,
    offer: Option<Offer>,
    allowed: Allowed,
}

fn model_line(harness: &Harness, model: &NamedValue) -> String {
    let efforts = match model.efforts.as_deref() {
        None => String::new(),
        Some([]) => ", no efforts".to_string(),
        Some(efforts) => format!(", efforts {}", joined(efforts)),
    };
    let lacks = harness.modes.iter();
    let lacks = lacks.filter(|mode| model.lacks.contains(&mode.value));
    let lacks = lacks.map(|mode| mode.name.as_str());
    let lacks = match lacks.collect::<Vec<&str>>() {
        none if none.is_empty() => String::new(),
        some => format!(", without the mode {}", joined(&some)),
    };
    let described = model.description.as_deref().and_then(on_one_line);
    let described = described.map_or_else(String::new, |text| format!(": {text}"));
    format!(
        "- {} “{}”{efforts}{lacks}{described}",
        model.value, model.name
    )
}

fn agent_lines(ready: &Ready, own: &Record) -> Vec<String> {
    let Ready {
        harness,
        offer,
        allowed,
    } = ready;
    let offer = offer.as_ref();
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
    lines.extend(shown.map(|model| model_line(harness, model)));
    lines.extend(and_more(models.len()).map(|more| format!("- {more}")));
    lines.extend(offer.map(|offer| mode::line(harness, offer, allowed)));
    lines
}

fn answer(agents: &[Ready], own: &Record, folders: &[PathBuf]) -> String {
    let mut lines = vec![match agents.len() {
        0 => "No agent is ready.".to_string(),
        1 => "1 agent is ready.".to_string(),
        many => format!("{many} agents are ready."),
    }];
    for ready in agents {
        lines.extend(agent_lines(ready, own));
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

impl Desk {
    fn asking(&self, caller: ThreadId) -> Result<&Record, &'static str> {
        if self.leaving.is_some() {
            return Err(NOTHING_READ);
        }
        self.store.thread(caller).ok_or(GONE)
    }

    pub(super) fn agents_answer(
        &self,
        caller: ThreadId,
        agents: Vec<(Harness, Option<Offer>)>,
    ) -> Called {
        let own = match self.asking(caller) {
            Ok(own) => own,
            Err(why) => return refused(why),
        };
        let folders = self.store.saved().start_folders(&own.folder);
        let folders: Vec<PathBuf> = folders.into_iter().map(PathBuf::from).collect();
        let agents = agents.into_iter().map(|(harness, offer)| Ready {
            allowed: self.allowed(caller, &harness.id),
            harness,
            offer,
        });
        let agents: Vec<Ready> = agents.collect();
        Called {
            text: answer(&agents, own, &folders),
            failed: false,
            about: None,
            files: Vec::new(),
        }
    }

    pub(super) fn agents_called(&self, caller: Caller) {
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
        self.look(caller, move || {
            let agents = reading.into_iter();
            let agents = agents.map(|(harness, offer)| (harness, offer.recv().ok().flatten()));
            Looked::Agents(agents.collect())
        });
    }
}
