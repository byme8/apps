use crate::server::event::{ConfigOption, NamedValue, OptionValue};

#[derive(Default)]
pub struct Options {
    agreed: Vec<ConfigOption>,
    pending: Vec<(String, OptionValue)>,
    shown: Vec<ConfigOption>,
    problem: Option<String>,
}

impl ConfigOption {
    pub fn values(&self) -> impl Iterator<Item = &NamedValue> {
        self.groups.iter().flat_map(|group| &group.values)
    }

    pub fn current_name(&self) -> &str {
        match &self.value {
            OptionValue::Choice(current) => self
                .values()
                .find(|named| named.value == *current)
                .map_or(current, |named| &named.name),
            OptionValue::Switch(true) => "On",
            OptionValue::Switch(false) => "Off",
        }
    }
}

impl Options {
    pub fn new(offered: Vec<ConfigOption>) -> Self {
        Self {
            shown: offered.clone(),
            agreed: offered,
            ..Self::default()
        }
    }

    pub fn list(&self) -> &[ConfigOption] {
        &self.shown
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

    pub fn choose(&mut self, id: &str, value: &OptionValue) -> bool {
        let changes = self
            .shown
            .iter()
            .any(|option| option.id == id && option.value != *value);
        if changes {
            self.problem = None;
            self.pending.push((id.to_string(), value.clone()));
            self.refresh();
        }
        changes
    }

    pub fn answer(&mut self, id: &str, outcome: Result<Vec<ConfigOption>, String>) {
        if let Some(at) = self.pending.iter().position(|(pending, _)| pending == id) {
            self.pending.remove(at);
        }
        match outcome {
            Ok(offered) => self.agreed = offered,
            Err(reason) => {
                let name = self.agreed.iter().find(|option| option.id == id);
                let name = name.map_or("The option", |option| option.name.as_str());
                self.problem = Some(format!("{name} was not changed: {reason}"));
            }
        }
        self.refresh();
    }

    fn refresh(&mut self) {
        self.shown.clone_from(&self.agreed);
        for (id, value) in &self.pending {
            if let Some(option) = self.shown.iter_mut().find(|option| option.id == *id) {
                option.value = value.clone();
            }
        }
    }
}
