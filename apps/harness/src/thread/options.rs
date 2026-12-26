use super::opening::Picked;
use crate::server::event::{ConfigOption, NamedValue, OptionValue};

pub const DEFAULT: &str = "Default";
pub const MODEL: &str = "model";
pub const EFFORT: &str = "effort";
pub const FAST: &str = "fast";
pub const MODE: &str = "mode";

#[derive(Default)]
pub struct Options {
    agreed: Vec<ConfigOption>,
    wished: Picked,
    pending: Vec<(String, OptionValue)>,
    shown: Vec<ConfigOption>,
    problem: Option<String>,
}

impl ConfigOption {
    pub fn values(&self) -> impl Iterator<Item = &NamedValue> {
        self.groups.iter().flat_map(|group| &group.values)
    }

    pub fn is_switch(&self) -> bool {
        match &self.value {
            Some(value) => matches!(value, OptionValue::Switch(_)),
            None => self.groups.is_empty(),
        }
    }

    pub fn current_name(&self) -> &str {
        match &self.value {
            None => DEFAULT,
            Some(OptionValue::Choice(current)) => self
                .values()
                .find(|named| named.value == *current)
                .map_or(current, |named| &named.name),
            Some(OptionValue::Switch(true)) => "On",
            Some(OptionValue::Switch(false)) => "Off",
        }
    }

    pub fn offers(&self, value: &OptionValue) -> bool {
        match value {
            OptionValue::Choice(wanted) => self.values().any(|named| named.value == *wanted),
            OptionValue::Switch(_) => self.is_switch(),
        }
    }
}

impl Options {
    pub fn with_wishes(offered: Vec<ConfigOption>, wished: Picked) -> Self {
        let mut options = Self {
            agreed: offered,
            wished,
            ..Self::default()
        };
        options.refresh();
        options
    }

    pub fn list(&self) -> &[ConfigOption] {
        &self.shown
    }

    pub fn agreed(&self) -> &[ConfigOption] {
        &self.agreed
    }

    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn forget_problem(&mut self) {
        self.problem = None;
    }

    pub fn replace(&mut self, offered: Vec<ConfigOption>) {
        self.agreed = offered;
        self.refresh();
    }

    pub fn settle(&mut self) {
        self.wished.clear();
        self.refresh();
    }

    fn changes(&self, id: &str, value: &OptionValue) -> bool {
        let mut shown = self.shown.iter();
        shown.any(|option| option.id == id && option.value.as_ref() != Some(value))
    }

    pub fn wish(&mut self, id: &str, value: &OptionValue) -> bool {
        let changes = self.changes(id, value);
        if changes {
            self.problem = None;
            self.wished.insert(id.to_string(), value.clone());
            self.refresh();
        }
        changes
    }

    pub fn choose(&mut self, id: &str, value: &OptionValue) -> bool {
        let changes = self.changes(id, value);
        if changes {
            self.problem = None;
            self.pending.push((id.to_string(), value.clone()));
            self.refresh();
        }
        changes
    }

    pub fn refuse(&mut self, id: &str, reason: &str) {
        let name = self.agreed.iter().find(|option| option.id == id);
        let name = name.map_or("The option", |option| option.name.as_str());
        self.problem = Some(format!("{name} was not changed: {reason}"));
    }

    pub fn answer(
        &mut self,
        id: &str,
        outcome: Result<Vec<ConfigOption>, String>,
    ) -> Option<OptionValue> {
        let asked = self.pending.iter().position(|(pending, _)| pending == id);
        let chosen = asked.map(|at| self.pending.remove(at).1);
        let accepted = outcome.is_ok();
        match outcome {
            Ok(offered) => self.agreed = offered,
            Err(reason) => self.refuse(id, &reason),
        }
        self.refresh();
        chosen.filter(|_| accepted)
    }

    fn refresh(&mut self) {
        self.shown.clone_from(&self.agreed);
        let pending = self.pending.iter().map(|(id, value)| (id, value));
        for (id, value) in self.wished.iter().chain(pending) {
            if let Some(option) = self.shown.iter_mut().find(|option| option.id == *id) {
                option.value = Some(value.clone());
            }
        }
    }
}
