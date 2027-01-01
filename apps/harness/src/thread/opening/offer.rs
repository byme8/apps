use crate::server::event::{AgentCommand, ConfigOption, OptionValue};
use crate::thread::Thread;
use crate::thread::options::{MODE, Options};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    pub options: Vec<ConfigOption>,
    pub commands: Vec<AgentCommand>,
}

pub fn without_values(mut options: Vec<ConfigOption>) -> Vec<ConfigOption> {
    for option in &mut options {
        option.value = None;
        option.running = None;
    }
    options
}

impl Offer {
    pub fn without_commands(self) -> Self {
        Self {
            commands: Vec::new(),
            ..self
        }
    }

    fn option(&self, id: &str) -> Option<&ConfigOption> {
        self.options.iter().find(|option| option.id == id)
    }

    pub fn name_of(&self, id: &str, value: &OptionValue, is_option_left: bool) -> String {
        let option = self.option(id);
        match value {
            OptionValue::Choice(value) if is_option_left => option
                .and_then(|option| option.values().find(|named| named.value == *value))
                .map_or(value, |named| &named.name)
                .clone(),
            _ => option.map_or(id, |option| &option.name).to_string(),
        }
    }
}

impl Thread {
    pub fn offer(&self) -> &Offer {
        &self.offer
    }

    pub fn expect(&mut self, offer: Offer) {
        if self.connected() || self.restoring.is_some() {
            return;
        }
        self.offer = offer;
        self.sleep();
    }

    pub(super) fn sleep(&mut self) {
        self.options = Options::with_wishes(self.offer.options.clone(), self.picked.clone());
    }

    pub fn pick_ahead(&mut self, id: &str, value: &OptionValue) -> bool {
        if self.connected() || !self.options.wish(id, value) {
            return false;
        }
        self.picked.insert(id.to_string(), value.clone());
        if id == MODE {
            self.owe_mode(None);
        }
        if let Some(restoring) = &mut self.restoring {
            restoring.wanted.insert(id.to_string(), value.clone());
        }
        true
    }

    pub(in crate::thread) fn offered(&mut self, options: Vec<ConfigOption>) {
        match &mut self.restoring {
            Some(restoring) => restoring.offered = options,
            None => self.offer.options = without_values(options),
        }
    }
}
