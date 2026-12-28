use super::whys::Why;
use crate::desk::Desk;
use crate::server::command::Command;
use crate::server::manual::ScenarioInfo;
use crate::thread::ThreadId;

const SERVER_EXITED: &str = "The server has exited.";

pub struct Saving {
    pub thread: ThreadId,
    pub form: u32,
    pub name: String,
}

fn name_problem(name: &str) -> Why {
    if name.is_empty() {
        return Some("Give the scenario a name.");
    }
    let is_valid = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (!is_valid).then_some("Use letters, digits and dashes only.")
}

pub fn problem(name: &str, about: &str, known: &[ScenarioInfo]) -> Why {
    let is_taken = known.iter().any(|known| known.name == name);
    name_problem(name)
        .or_else(|| is_taken.then_some("A scenario with this name already exists."))
        .or_else(|| {
            about
                .is_empty()
                .then_some("Say in a few words what it shows.")
        })
}

impl Desk {
    pub(super) fn save_by_hand(&mut self, saving: Saving, about: &str) {
        let blocked = self.stand(Some(saving.thread)).why_blocked();
        let known = &self.console.scenarios;
        let refused = blocked.or_else(|| problem(&saving.name, about, known));
        if refused.is_some() {
            self.console.answer(saving.form, refused);
            return;
        }
        self.command_by_hand(Command::SaveScenario {
            thread: saving.thread,
            name: saving.name.clone(),
            about: about.to_string(),
        });
        self.console.saving.push_back(saving);
    }

    pub(super) fn saved_by_hand(&mut self) {
        let Some(Saving { thread, form, name }) = self.console.saving.pop_front() else {
            return;
        };
        let line = format!("Saved as {name}. It is listed under Saved.");
        self.console.played_mut(thread).log.note(line);
        self.console.answer(form, None);
    }

    pub(super) fn save_refused(&mut self, problem: &str) {
        if let Some(saving) = self.console.saving.pop_front() {
            self.console.answer(saving.form, Some(problem));
        }
    }

    pub(super) fn saves_lost(&mut self) {
        while !self.console.saving.is_empty() {
            self.save_refused(SERVER_EXITED);
        }
    }
}
