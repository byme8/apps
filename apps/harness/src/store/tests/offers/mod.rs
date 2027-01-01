use std::path::Path;

use super::support::{Scratch, open};
use crate::server::event::{AgentCommand, ConfigOption, NamedValue, ValueGroup};
use crate::store::conversation::{NO_FOLDER, Offered, Open, keep_offer};
use crate::thread::opening::offer::Offer;

const AGENT: &str = "one";
const OWN: &str = "/own";
const OTHER: &str = "/other";

fn option(id: &str, values: &[&str]) -> ConfigOption {
    let value = |name: &&str| NamedValue {
        value: (*name).to_string(),
        name: (*name).to_string(),
        description: None,
        efforts: None,
        lacks: Vec::new(),
    };
    ConfigOption {
        id: id.to_string(),
        name: id.to_string(),
        description: None,
        value: None,
        running: None,
        groups: vec![ValueGroup {
            name: None,
            values: values.iter().map(value).collect(),
        }],
    }
}

fn of(folder: &str, at: u64, word: &str) -> Offered {
    let command = AgentCommand {
        name: format!("{word}-command"),
        description: String::new(),
        hint: None,
    };
    Offered {
        harness: AGENT.to_string(),
        folder: folder.to_string(),
        at,
        offer: Offer {
            options: vec![option("model", &[word]), option("mode", &[word])],
            commands: vec![command],
        },
    }
}

fn general(at: u64) -> Offered {
    let mut general = of(NO_FOLDER, at, "general");
    general.offer.commands.clear();
    general
}

fn read(kept: &[Offered], folder: &str) -> Option<Vec<String>> {
    let scratch = Scratch::new();
    let database = Open::at(scratch.path()).expect("a database");
    for offered in kept {
        keep_offer(&database, offered).expect("a kept offer");
    }
    drop(database);
    let store = open(&scratch);
    let reading = store.conversations().read_offer(AGENT, Path::new(folder));
    let Offer { options, commands } = reading.recv().expect("an answer")?;
    let values = options.iter().flat_map(|option| {
        let values = option.groups.iter().flat_map(|group| &group.values);
        values.map(|value| format!("{} {}", option.id, value.value))
    });
    let commands = commands.into_iter().map(|command| command.name);
    Some(values.chain(commands).collect())
}

fn is(found: Option<Vec<String>>, wanted: &[&str]) {
    assert_eq!(found.expect("an offer"), wanted);
}

#[test]
fn the_offer_of_the_folder_wins_over_a_newer_one_of_another() {
    let kept = [of(OWN, 1, "own"), of(OTHER, 5, "other")];
    is(read(&kept, OWN), &["model own", "mode own", "own-command"]);
}

#[test]
fn a_newer_general_reading_replaces_the_models_and_nothing_else() {
    let kept = [of(OWN, 1, "own"), general(2)];
    is(
        read(&kept, OWN),
        &["model general", "mode own", "own-command"],
    );
}

#[test]
fn an_older_general_reading_replaces_nothing() {
    let kept = [of(OWN, 2, "own"), general(1)];
    is(read(&kept, OWN), &["model own", "mode own", "own-command"]);
}

#[test]
fn a_folder_without_its_own_offer_gets_the_newest_one_without_commands() {
    let kept = [of(OWN, 1, "own"), of(OTHER, 2, "other")];
    is(read(&kept, "/new"), &["model other", "mode other"]);
    let kept = [of(OTHER, 2, "other"), general(3)];
    is(read(&kept, "/new"), &["model general", "mode general"]);
}

#[test]
fn an_agent_is_never_offered_what_another_one_told() {
    let mut other = of(OWN, 1, "own");
    other.harness = "two".to_string();
    assert_eq!(read(&[other], OWN), None);
}
