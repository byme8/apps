use std::collections::{BTreeMap, HashMap};

use super::Harness;
use crate::link::threads::ThreadTitle;
use crate::thread::message::Sender;
use crate::thread::{ThreadId, UNKNOWN_AGENT};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    agents: BTreeMap<String, String>,
    threads: HashMap<ThreadId, String>,
    main: Option<ThreadId>,
}

impl Names {
    pub fn new(harnesses: &[Harness], threads: impl Iterator<Item = (ThreadId, String)>) -> Self {
        let named = harnesses.iter();
        let named = named.map(|harness| (harness.id.clone(), harness.name.clone()));
        Self {
            agents: named.collect(),
            threads: threads.collect(),
            main: None,
        }
    }

    pub fn led_by(self, main: Option<ThreadId>) -> Self {
        Self { main, ..self }
    }

    pub fn is_main(&self, thread: ThreadId) -> bool {
        self.main == Some(thread)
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

    pub fn titles(&self) -> Vec<ThreadTitle> {
        let titles = self.threads.iter().map(|(thread, title)| ThreadTitle {
            thread: thread.0,
            title: title.clone(),
        });
        let mut titles: Vec<ThreadTitle> = titles.collect();
        titles.sort_by_key(|one| one.thread);
        titles
    }

    pub fn sender<'a>(&'a self, sender: &'a Sender) -> &'a str {
        let present = self.threads.get(&sender.thread);
        present.unwrap_or(&sender.title)
    }
}
