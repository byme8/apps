use super::restore::{Lost, Restoring};
use crate::harness::Mode;
use crate::harness::level::{Level, as_strict};
use crate::server::event::OptionValue;
use crate::thread::options::MODE;
use crate::thread::{Outcome, Thread};

#[derive(Clone, Debug, Default)]
pub struct Modes {
    known: Vec<Mode>,
    due: Option<Level>,
}

impl Modes {
    fn named(&self, mode: &OptionValue) -> Option<&Mode> {
        let mut known = self.known.iter();
        known.find(|known| *mode == OptionValue::Choice(known.value.clone()))
    }

    fn level_of(&self, mode: &OptionValue) -> Level {
        self.named(mode).map_or(Level::UNKNOWN, |mode| mode.level)
    }
}

impl Thread {
    pub fn know_modes(&mut self, known: Vec<Mode>) {
        self.modes.known = known;
    }

    pub fn mode_due(&self) -> Option<Level> {
        self.modes.due
    }

    pub fn owe_mode(&mut self, due: Option<Level>) {
        self.modes.due = due;
    }

    pub fn accept_mode(&mut self, value: &OptionValue) -> bool {
        if self.modes.due.is_none() || !self.connected() || !self.is_agreed(value) {
            return false;
        }
        self.modes.due = None;
        self.picked.insert(MODE.to_string(), value.clone());
        true
    }

    fn mode_instead(&self, missing: &OptionValue) -> Option<OptionValue> {
        let mut agreed = self.options.agreed().iter();
        let option = agreed.find(|option| option.id == MODE)?;
        let choice = |mode: &Mode| OptionValue::Choice(mode.value.clone());
        let known = self.modes.known.iter();
        let offered = known.filter(|mode| option.offers(&choice(mode)));
        as_strict(offered, self.modes.level_of(missing)).map(choice)
    }

    fn is_for_first_task(&self, restoring: &Restoring) -> bool {
        restoring.is_first && self.held_agent_message().is_some()
    }

    pub(super) fn turn_mode(&self, restoring: &mut Restoring) -> bool {
        if restoring.lost.is_some() || self.is_for_first_task(restoring) {
            return false;
        }
        let Some(missing) = restoring.wanted.get(MODE).cloned() else {
            return false;
        };
        let Some(instead) = self.mode_instead(&missing) else {
            return false;
        };
        let wanted = &mut restoring.wanted;
        wanted.insert(MODE.to_string(), instead.clone());
        restoring.lost = Some(Lost { missing, instead });
        true
    }

    pub(super) fn take_mode(&mut self, lost: Option<Lost>) -> Option<Outcome> {
        let Lost { missing, instead } = lost?;
        if self.picked.get(MODE) != Some(&missing) || !self.is_agreed(&instead) {
            return None;
        }
        self.note_mode(&missing, &instead);
        self.picked.insert(MODE.to_string(), instead);
        Some(Outcome::OptionsChanged)
    }

    pub fn agreed_mode(&self) -> Option<OptionValue> {
        let mut agreed = self.options.agreed().iter();
        agreed.find(|option| option.id == MODE)?.value.clone()
    }

    fn is_agreed(&self, mode: &OptionValue) -> bool {
        self.agreed_mode().as_ref() == Some(mode)
    }

    pub(super) fn tell_lost_mode(&mut self, before: Option<OptionValue>) {
        if let Some((before, now)) = before.zip(self.agreed_mode())
            && before != now
        {
            self.note_mode(&before, &now);
        }
    }

    pub(super) fn note_mode(&mut self, gone: &OptionValue, now: &OptionValue) {
        let (gone, now) = (self.mode_name(gone), self.mode_name(now));
        let note = format!("{gone} is not offered here. This thread uses {now}.");
        self.transcript.note_before(self.held(), note);
    }

    pub fn note_carried(&mut self, gone: &str, now: Option<&Mode>) {
        let agent = &self.agent;
        let note = match now {
            Some(now) => format!(
                "{agent} has no mode equal to {gone}. This thread uses {}.",
                now.name
            ),
            None => format!(
                "{agent} has no mode as strict as {gone}. Nothing is sent until you pick a mode."
            ),
        };
        self.transcript.note_before(None, note);
    }

    pub(super) fn demand_mode(&mut self) -> Vec<Outcome> {
        let picked = self.picked.get(MODE).cloned();
        let Some(missing) = picked.filter(|picked| !self.is_agreed(picked)) else {
            return Vec::new();
        };
        self.modes.due = Some(self.modes.level_of(&missing));
        self.picked.remove(MODE);
        let gone = self.mode_name(&missing);
        let note = format!("{gone} is not in force here. Nothing is sent until you pick a mode.");
        self.transcript.note_before(self.held(), note);
        let given_back = self.give_up_held().map(Outcome::GiveBack);
        given_back
            .into_iter()
            .chain([Outcome::OptionsChanged])
            .collect()
    }

    fn mode_name(&self, mode: &OptionValue) -> String {
        self.modes.named(mode).map_or_else(
            || self.offer.name_of(MODE, mode, true),
            |known| known.name.clone(),
        )
    }
}
