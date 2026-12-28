use std::collections::{BTreeMap, HashMap};

use super::Harness;
use crate::thread::message::Sender;
use crate::thread::{ThreadId, UNKNOWN_AGENT};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    agents: BTreeMap<String, String>,
    threads: HashMap<ThreadId, String>,
}

impl Names {
    pub fn new(harnesses: &[Harness], threads: impl Iterator<Item = (ThreadId, String)>) -> Self {
        let named = harnesses.iter();
        let named = named.map(|harness| (harness.id.clone(), harness.name.clone()));
        Self {
            agents: named.collect(),
            threads: threads.collect(),
        }
    }

    pub fn of<'a>(&'a self, harness: &'a str) -> &'a str {
        if harness.is_empty() {
            return UNKNOWN_AGENT;
        }
        self.agents.get(harness).map_or(harness, String::as_str)
    }

    pub fn holds(&self, thread: ThreadId) -> bool {
        self.threads.contains_key(&thread)
    }

    pub fn sender<'a>(&'a self, sender: &'a Sender) -> &'a str {
        let present = self.threads.get(&sender.thread);
        present.unwrap_or(&sender.title)
    }
}
