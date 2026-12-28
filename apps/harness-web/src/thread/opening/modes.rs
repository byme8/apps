use super::Picked;
use super::restore::{Lost, Restoring};
use crate::harness::Mode;
use crate::server::event::OptionValue;
use crate::thread::options::MODE;
use crate::thread::{Outcome, Thread};

#[derive(Clone, Debug, Default)]
pub struct ModeRules {
    pub known: Vec<Mode>,
    pub asking: String,
    pub default: Option<String>,
    pub is_from_agent: bool,
}

impl ModeRules {
    fn instead(&self) -> Vec<&str> {
        match (&self.default, self.is_from_agent) {
            (Some(default), true) => vec![default, &self.asking],
            (None, true) | (Some(_), false) => vec![&self.asking],
            (None, false) => Vec::new(),
        }
    }

    fn is_default(&self, mode: &OptionValue) -> bool {
        let default = self.default.as_ref().filter(|_| self.is_from_agent);
        default.is_some_and(|default| *mode == OptionValue::Choice(default.clone()))
    }
}

impl Thread {
    pub fn mind_modes(&mut self, modes: ModeRules) {
        self.modes = modes;
    }

    fn mode_instead(&self, wanted: &Picked) -> Option<Lost> {
        let missing = wanted.get(MODE)?.clone();
        let mut agreed = self.options.agreed().iter();
        let option = agreed.find(|option| option.id == MODE)?;
        let instead = self.modes.instead().into_iter();
        let mut instead = instead.map(|mode| OptionValue::Choice(mode.to_string()));
        let instead = instead.find(|mode| option.offers(mode))?;
        Some(Lost { missing, instead })
    }

    pub(super) fn turn_mode(&self, restoring: &mut Restoring) -> bool {
        if !restoring.is_first {
            return false;
        }
        let Some(lost) = self.mode_instead(&restoring.wanted) else {
            return false;
        };
        let mode = lost.instead.clone();
        restoring.wanted.insert(MODE.to_string(), mode);
        restoring.lost = Some(lost);
        true
    }

    pub(super) fn take_mode(&mut self, lost: Option<Lost>) -> Option<Outcome> {
        let Lost { missing, instead } = lost?;
        let mut agreed = self.options.agreed().iter();
        let is_set = agreed.any(|o| o.id == MODE && o.value.as_ref() == Some(&instead));
        if !is_set || self.picked.get(MODE) != Some(&missing) {
            return None;
        }
        let gone = self.mode_name(&missing);
        let now = self.mode_name(&instead);
        let why = if self.modes.is_default(&instead) {
            "your default mode".to_string()
        } else {
            format!("in which {} asks the most", self.agent)
        };
        let note = format!("{gone} is not offered here. This thread uses {now}, {why}.");
        self.transcript.note_before(self.held(), note);
        self.picked.insert(MODE.to_string(), instead);
        Some(Outcome::OptionsChanged)
    }

    fn mode_name(&self, mode: &OptionValue) -> String {
        let mut known = self.modes.known.iter();
        let found = known.find(|known| *mode == OptionValue::Choice(known.value.clone()));
        found.map_or_else(
            || self.offer.name_of(MODE, mode, true),
            |known| known.name.clone(),
        )
    }
}
