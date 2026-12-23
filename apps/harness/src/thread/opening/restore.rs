use super::Picked;
use super::offer::without_values;
use crate::server::event::{ConfigOption, OptionValue};
use crate::thread::options::Options;
use crate::thread::state::State;
use crate::thread::{Outcome, Thread};

pub struct Restoring {
    pub(super) wanted: Picked,
    pub(super) offered: Vec<ConfigOption>,
    asked: Option<String>,
}

impl Thread {
    pub(super) fn put_back_options(&mut self, offered: Vec<ConfigOption>) -> Vec<Outcome> {
        self.options = Options::with_wishes(offered.clone(), self.picked.clone());
        self.restoring = Some(Restoring {
            wanted: self.picked.clone(),
            offered,
            asked: None,
        });
        self.restore()
    }

    fn restore(&mut self) -> Vec<Outcome> {
        let Some(mut restoring) = self.restoring.take() else {
            return Vec::new();
        };
        for option in self.options.agreed() {
            let wanted = restoring.wanted.get(&option.id);
            let Some(value) = wanted.filter(|value| option.offers(value)).cloned() else {
                continue;
            };
            restoring.wanted.remove(&option.id);
            if option.value.as_ref() != Some(&value) {
                let option = option.id.clone();
                restoring.asked = Some(option.clone());
                self.restoring = Some(restoring);
                return vec![Outcome::Restore { option, value }];
            }
        }
        self.options.settle();
        self.state.opened();
        let is_changed = self.leave_out(&restoring.wanted);
        self.offer.options = without_values(restoring.offered);
        let followed = self.follow_options();
        let left_out = is_changed.then_some(Outcome::OptionsChanged);
        followed.or(left_out).into_iter().collect()
    }

    fn leave_out(&mut self, unoffered: &Picked) -> bool {
        for (id, value) in unoffered {
            self.picked.remove(id);
            let is_option_left = self.options.agreed().iter().any(|option| option.id == *id);
            let name = self.offer.name_of(id, value, is_option_left);
            let note = format!(
                "{name} is not offered any more. {} uses its default.",
                self.agent
            );
            self.transcript.note_before(self.held(), note);
        }
        !unoffered.is_empty()
    }

    pub fn set_option(&mut self, id: &str, value: &OptionValue) -> bool {
        self.connected() && self.options.choose(id, value)
    }

    pub(in crate::thread) fn option_answered(
        &mut self,
        id: &str,
        outcome: Result<Vec<ConfigOption>, String>,
    ) -> Vec<Outcome> {
        if let Some(restoring) = &mut self.restoring {
            if restoring.asked.as_deref() != Some(id) {
                return Vec::new();
            }
            restoring.asked = None;
            match outcome {
                Ok(offered) => self.options.replace(offered),
                Err(reason) => self.options.refuse(id, &reason),
            }
            return self.restore();
        }
        let mut outcomes = Vec::new();
        if let Some(value) = self.options.answer(id, outcome) {
            self.picked.insert(id.to_string(), value.clone());
            outcomes.push(Outcome::OptionPicked {
                option: id.to_string(),
                value,
            });
        }
        outcomes.extend(self.follow_options());
        outcomes
    }

    pub(in crate::thread) fn follow_options(&mut self) -> Option<Outcome> {
        if matches!(self.state, State::Closed | State::Loading) {
            return None;
        }
        let mut changed = false;
        for option in self.options.agreed() {
            if let Some(picked) = self.picked.get_mut(&option.id)
                && let Some(value) = option.value.as_ref().filter(|value| *value != picked)
            {
                picked.clone_from(value);
                changed = true;
            }
        }
        changed.then_some(Outcome::OptionsChanged)
    }
}
