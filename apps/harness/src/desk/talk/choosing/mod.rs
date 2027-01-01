mod shown;
mod switching;

use super::{Talk, Told};
use crate::harness::Harness;
use crate::link::compose::message_box::AgentCommand;
use crate::link::compose::options::{Options, Worth};
use crate::server::command::Command;
use crate::server::event::OptionValue;
use crate::thread::message::SendMode;
use crate::thread::opening::offer::Offer;
use crate::thread::options::{MODE, MODEL};

struct Other {
    harness: Harness,
    offer: Option<Offer>,
}

#[derive(Default)]
pub struct Offers {
    others: Vec<Other>,
}

pub struct Outfit {
    pub send_mode: SendMode,
    pub others: Vec<Harness>,
}

impl Offers {
    pub fn others(&self) -> impl Iterator<Item = &str> {
        self.others.iter().map(|other| other.harness.id.as_str())
    }

    pub fn keep(&mut self, harness: &str, offer: Offer) {
        let mut others = self.others.iter_mut();
        if let Some(other) = others.find(|other| other.harness.id == harness) {
            other.offer = Some(offer);
        }
    }
}

impl Talk {
    pub fn fit_out(&mut self, outfit: Outfit) {
        self.thread.set_send_mode(outfit.send_mode);
        let mut before = std::mem::take(&mut self.offers.others);
        let others = outfit.others.into_iter().map(|harness| {
            let mut known = before.iter_mut();
            let known = known.find(|other| other.harness.id == harness.id);
            let offer = known.and_then(|other| other.offer.take());
            Other { harness, offer }
        });
        self.offers.others = others.collect();
        for other in self.offers.others() {
            self.read_offer_of(other);
        }
    }

    fn offer_of(&self, harness: &str) -> Option<&Offer> {
        let mut others = self.offers.others.iter();
        let other = others.find(|other| other.harness.id == harness)?;
        other.offer.as_ref()
    }

    pub fn lacks(&self, harness: &str, model: &str) -> Vec<String> {
        let options = self.offer_of(harness).into_iter();
        let mut options = options.flat_map(|offer| &offer.options);
        let models = options.find(|option| option.id == MODEL);
        let named = models.and_then(|models| models.values().find(|named| named.value == model));
        named.map(|named| named.lacks.clone()).unwrap_or_default()
    }

    pub fn options(&self) -> Option<Options> {
        let others = self.ready_others();
        let options = self.thread.options().list();
        if options.is_empty() && others.is_empty() && self.thread.connected() {
            return None;
        }
        Some(self.shown_options(others, self.blocked()))
    }

    pub fn commands(&self) -> Vec<AgentCommand> {
        let commands = self.thread.commands().iter();
        let commands = commands.map(|command| {
            let words: Vec<&str> = command.description.split_whitespace().collect();
            AgentCommand {
                name: command.name.clone(),
                description: words.join(" "),
                hint: command.hint.clone(),
            }
        });
        commands.collect()
    }

    pub(super) fn set_option(&mut self, option: &str, worth: Worth) {
        let value = match worth {
            Worth::Choice { value } => OptionValue::Choice(value),
            Worth::Switch { is_on } => OptionValue::Switch(is_on),
        };
        if option == MODE && self.thread.accept_mode(&value) {
            self.tell(Told::OptionPicked {
                id: option.to_string(),
                value,
            });
        } else if self.thread.set_option(option, &value) {
            self.command(Command::SetOption {
                thread: self.thread.id,
                option: option.to_string(),
                value,
            });
        } else if self.thread.pick_ahead(option, &value) {
            self.tell(Told::OptionPicked {
                id: option.to_string(),
                value,
            });
        }
    }
}
