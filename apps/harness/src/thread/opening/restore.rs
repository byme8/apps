use super::Picked;
use super::offer::without_values;
use crate::server::event::{ConfigOption, OptionValue};
use crate::thread::options::{MODE, Options};
use crate::thread::state::State;
use crate::thread::{Outcome, Thread};

const OTHER_MODE: &str = "the agent chose another one";

pub struct Restoring {
    pub(super) wanted: Picked,
    pub(super) offered: Vec<ConfigOption>,
    asked: Option<String>,
    pub(super) is_first: bool,
    pub(super) lost: Option<Lost>,
}

pub(super) struct Lost {
    pub(super) missing: OptionValue,
    pub(super) instead: OptionValue,
}

impl Thread {
    pub(super) fn put_back_options(
        &mut self,
        offered: Vec<ConfigOption>,
        is_first: bool,
    ) -> Vec<Outcome> {
        self.options = Options::with_wishes(offered.clone(), self.picked.clone());
        self.restoring = Some(Restoring {
            wanted: self.picked.clone(),
            offered,
            asked: None,
            is_first,
            lost: None,
        });
        self.restore()
    }

    fn next_to_set(&self, wanted: &mut Picked) -> Option<(String, OptionValue)> {
        self.options.agreed().iter().find_map(|option| {
            let is_offered = |value: &&OptionValue| option.offers(value);
            let value = wanted.get(&option.id).filter(is_offered).cloned()?;
            wanted.remove(&option.id);
            let is_set = option.value.as_ref() == Some(&value);
            (!is_set).then(|| (option.id.clone(), value))
        })
    }

    fn restore(&mut self) -> Vec<Outcome> {
        let Some(mut restoring) = self.restoring.take() else {
            return Vec::new();
        };
        loop {
            if let Some((option, value)) = self.next_to_set(&mut restoring.wanted) {
                restoring.asked = Some(option.clone());
                self.restoring = Some(restoring);
                return vec![Outcome::Restore { option, value }];
            }
            if !self.turn_mode(&mut restoring) {
                break;
            }
        }
        self.options.settle();
        self.state.opened();
        let turned = self.take_mode(restoring.lost.take());
        let given_back = self.keep_in_mode();
        let is_changed = self.leave_out(&restoring.wanted);
        self.offer.options = without_values(restoring.offered);
        let followed = self.follow_options();
        let left_out = is_changed.then_some(Outcome::OptionsChanged);
        let changed = followed.or(left_out).or(turned);
        given_back.into_iter().chain(changed).collect()
    }

    fn keep_in_mode(&mut self) -> Option<Outcome> {
        let sent = self.sent.as_ref().filter(|sent| sent.is_held)?;
        let picked = self.picked.get(MODE)?;
        let mut agreed = self.options.agreed().iter();
        let is_agreed = agreed.any(|o| o.id == MODE && o.value.as_ref() == Some(picked));
        if sent.outgoing.message.from.is_none() || is_agreed {
            return None;
        }
        if self.options.problem().is_none() {
            self.options.refuse(MODE, OTHER_MODE);
        }
        self.give_up_held().map(Outcome::GiveBack)
    }

    fn leave_out(&mut self, unoffered: &Picked) -> bool {
        for (id, value) in unoffered {
            self.picked.remove(id);
            if *value == OptionValue::Switch(false) {
                continue;
            }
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
