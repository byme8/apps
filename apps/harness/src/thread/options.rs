use super::opening::Picked;
use crate::server::event::{ConfigOption, NamedValue, OptionValue, ValueGroup};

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
        self.value
            .as_ref()
            .map_or(DEFAULT, |value| self.name_of(value))
    }

    pub fn running_name(&self) -> Option<&str> {
        let running = self.running.as_ref()?;
        (self.value.as_ref() != Some(running)).then(|| self.name_of(running))
    }

    fn name_of<'a>(&'a self, value: &'a OptionValue) -> &'a str {
        match value {
            OptionValue::Choice(current) => self
                .values()
                .find(|named| named.value == *current)
                .map_or(current, |named| &named.name),
            OptionValue::Switch(true) => "On",
            OptionValue::Switch(false) => "Off",
        }
    }

    pub fn offers(&self, value: &OptionValue) -> bool {
        match value {
            OptionValue::Choice(wanted) => self.values().any(|named| named.value == *wanted),
            OptionValue::Switch(_) => self.is_switch(),
        }
    }
}

fn capitalised(value: &str) -> String {
    let mut letters = value.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn effort_of_model(known: Option<ConfigOption>, efforts: &[String]) -> Option<ConfigOption> {
    if efforts.is_empty() {
        return None;
    }
    let mut effort = known.unwrap_or_else(|| ConfigOption {
        id: EFFORT.to_string(),
        name: "Effort".to_string(),
        description: None,
        value: None,
        running: None,
        groups: Vec::new(),
    });
    let values = efforts.iter().map(|value| {
        let known = effort.values().find(|named| named.value == *value);
        known.cloned().unwrap_or_else(|| NamedValue {
            value: value.clone(),
            name: capitalised(value),
            description: None,
            efforts: None,
            lacks: Vec::new(),
        })
    });
    let values = values.collect();
    effort.groups = vec![ValueGroup { name: None, values }];
    Some(effort)
}

fn with_efforts_of(mut offered: Vec<ConfigOption>, picked: &Picked) -> Vec<ConfigOption> {
    let model = offered.iter().position(|option| option.id == MODEL);
    let Some((at, OptionValue::Choice(wanted))) = model.zip(picked.get(MODEL)) else {
        return offered;
    };
    let model = offered[at].values().find(|named| named.value == *wanted);
    let efforts = model.and_then(|named| named.efforts.clone());
    if let Some(efforts) = efforts
        && offered[at].value.is_none()
    {
        let known = offered.iter().position(|option| option.id == EFFORT);
        let place = known.unwrap_or(at + 1);
        let known = known.map(|known| offered.remove(known));
        if let Some(effort) = effort_of_model(known, &efforts) {
            offered.insert(place, effort);
        }
    }
    offered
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
        self.shown = with_efforts_of(self.agreed.clone(), &self.wished);
        let pending = self.pending.iter().map(|(id, value)| (id, value));
        for (id, value) in self.wished.iter().chain(pending) {
            if let Some(option) = self.shown.iter_mut().find(|option| option.id == *id)
                && (id != EFFORT || option.value.is_some() || option.offers(value))
            {
                option.value = Some(value.clone());
            }
        }
    }
}
