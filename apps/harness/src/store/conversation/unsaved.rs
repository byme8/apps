use rust_database::Result;

use super::{Open, Save, write};
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::Speaker;
use crate::thread::transcript::saving::{Changed, Collected};

const HOPELESS: [&str; 7] = [
    "deleted identity",
    "record too large",
    "index key exceeds",
    "duplicate mutation",
    "does not grow",
    "size limit",
    "invalid UTF-8",
];

pub fn is_hopeless(e: &str) -> bool {
    HOPELESS.iter().any(|hopeless| e.contains(hopeless))
}

fn name(content: &Changed) -> &'static str {
    match content {
        Changed::User(_) => "A message",
        Changed::Grown(grown) => match grown.speaker {
            Speaker::User => "A message",
            Speaker::Agent => "A reply",
            Speaker::Thought => "A thought",
            Speaker::Note
            | Speaker::Context
            | Speaker::Notes
            | Speaker::Break
            | Speaker::Fork
            | Speaker::Compaction => "A note",
        },
        Changed::Tool(_) => "A tool call",
        Changed::Plan(_) => "A plan",
        Changed::Page(_) => "A page",
    }
}

pub fn write_each(open: &Open, save: &mut Save, mut lost: impl FnMut(&str, String)) -> Result<()> {
    let last = save.collected.last;
    let part = |save: &Save, collected: Collected| Save {
        thread: save.thread,
        harness: save.harness.clone(),
        folder: save.folder.clone(),
        unsent: save
            .unsent
            .clone()
            .filter(|_| !collected.withdrawn.is_empty()),
        collected: Collected { last, ..collected },
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: None,
        sub_agents: Vec::new(),
    };
    let mut put = |part: &Save, what: &str| match write(open, part) {
        Err(e) if is_hopeless(&e.to_string()) => {
            lost(what, e.to_string());
            Ok(())
        }
        written => written,
    };
    while let Some(change) = save.collected.entries.first() {
        let one = Collected {
            entries: vec![change.clone()],
            ..Collected::default()
        };
        put(&part(save, one), name(&change.content))?;
        save.collected.entries.remove(0);
    }
    let withdrawn = Collected {
        withdrawn: save.collected.withdrawn.clone(),
        ..Collected::default()
    };
    put(&part(save, withdrawn), "A removed message")?;
    save.collected.withdrawn.clear();
    while let Some(run) = save.sub_agents.pop() {
        let one = Save {
            sub_agents: vec![run.clone()],
            ..part(save, Collected::default())
        };
        if let Err(e) = put(&one, "A sub-agent") {
            save.sub_agents.push(run);
            return Err(e);
        }
    }
    put(save, "The state of the agent's session")
}
