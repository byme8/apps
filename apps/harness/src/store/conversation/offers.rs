use rust_database::{Entity, Layout, Query, Result, Row, Snapshot, decode_previous};
use serde::{Deserialize, Serialize};

use super::older::{offers_v1, offers_v2};
use super::save::clipped;
use super::writes::Writes;
use super::{Open, first};
use crate::server::event::{AgentCommand, ConfigOption, NamedValue, ValueGroup};
use crate::thread::opening::offer::Offer;
use crate::thread::options::MODEL;

pub const NO_FOLDER: &str = "";

const GROUP: u64 = 0;
const DESCRIPTION: usize = 1024;
const LARGEST: usize = 512 * 1024;

fn upgrade(version: u32, body: &[u8]) -> Result<StoredOffer> {
    match version {
        1 => decode_previous::<offers_v1::StoredOffer>(body).map(Into::into),
        2 => decode_previous::<offers_v2::StoredOffer>(body).map(Into::into),
        other => Err(format!("an offer has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(
    name = "offers",
    version = 3,
    upgrade = upgrade,
    unique(of_folder = (harness, folder)),
    descending(newest = (harness, at))
)]
pub struct StoredOffer {
    pub harness: String,
    pub folder: String,
    pub at: u64,
    pub options: Vec<StoredOption>,
    pub commands: Vec<StoredCommand>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredOption {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub groups: Vec<StoredGroup>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredGroup {
    pub name: Option<String>,
    pub values: Vec<StoredValue>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredValue {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
    pub efforts: Option<Vec<String>>,
    pub lacks: Vec<String>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredCommand {
    pub name: String,
    pub description: String,
    pub hint: Option<String>,
}

#[derive(Clone)]
pub struct Offered {
    pub harness: String,
    pub folder: String,
    pub at: u64,
    pub offer: Offer,
}

impl Offered {
    pub fn with_newer_models(mut self, general: Option<&Self>) -> Offer {
        let is_model = |option: &&ConfigOption| option.id == MODEL;
        let newer = general.filter(|general| general.at > self.at);
        let models = newer.and_then(|newer| newer.offer.options.iter().find(is_model));
        let mut own = self.offer.options.iter_mut();
        if let Some(models) = models
            && let Some(own) = own.find(|option| option.id == MODEL)
        {
            own.groups.clone_from(&models.groups);
        }
        self.offer
    }
}

fn short(description: Option<&String>) -> Option<String> {
    description.map(|text| clipped(text, DESCRIPTION))
}

fn stored_option(option: &ConfigOption) -> StoredOption {
    let value = |named: &NamedValue| StoredValue {
        value: named.value.clone(),
        name: named.name.clone(),
        description: short(named.description.as_ref()),
        efforts: named.efforts.clone(),
        lacks: named.lacks.clone(),
    };
    let group = |group: &ValueGroup| StoredGroup {
        name: group.name.clone(),
        values: group.values.iter().map(value).collect(),
    };
    StoredOption {
        id: option.id.clone(),
        name: option.name.clone(),
        description: short(option.description.as_ref()),
        groups: option.groups.iter().map(group).collect(),
    }
}

fn stored_command(command: &AgentCommand) -> StoredCommand {
    StoredCommand {
        name: command.name.clone(),
        description: clipped(&command.description, DESCRIPTION),
        hint: short(command.hint.as_ref()),
    }
}

fn is_too_large(stored: &StoredOffer) -> Result<bool> {
    Ok(serde_json::to_string(stored)?.len() > LARGEST)
}

fn stored(offered: &Offered) -> Result<Option<StoredOffer>> {
    let Offer { options, commands } = &offered.offer;
    let mut stored = StoredOffer {
        harness: offered.harness.clone(),
        folder: offered.folder.clone(),
        at: offered.at,
        options: options.iter().map(stored_option).collect(),
        commands: commands.iter().map(stored_command).collect(),
    };
    if is_too_large(&stored)? {
        for command in &mut stored.commands {
            command.description.clear();
        }
    }
    if is_too_large(&stored)? {
        stored.commands.clear();
    }
    Ok((!is_too_large(&stored)?).then_some(stored))
}

fn shown(stored: StoredOffer) -> Offered {
    let value = |stored: StoredValue| NamedValue {
        value: stored.value,
        name: stored.name,
        description: stored.description,
        efforts: stored.efforts,
        lacks: stored.lacks,
    };
    let group = |stored: StoredGroup| ValueGroup {
        name: stored.name,
        values: stored.values.into_iter().map(value).collect(),
    };
    let option = |stored: StoredOption| ConfigOption {
        id: stored.id,
        name: stored.name,
        description: stored.description,
        value: None,
        running: None,
        groups: stored.groups.into_iter().map(group).collect(),
    };
    let command = |stored: StoredCommand| AgentCommand {
        name: stored.name,
        description: stored.description,
        hint: stored.hint,
    };
    Offered {
        harness: stored.harness,
        folder: stored.folder,
        at: stored.at,
        offer: Offer {
            options: stored.options.into_iter().map(option).collect(),
            commands: stored.commands.into_iter().map(command).collect(),
        },
    }
}

fn of_folder(view: &Snapshot, harness: &str, folder: &str) -> Result<Option<Row<StoredOffer>>> {
    first(view, &Query::equal("of_folder", (harness, folder)))
}

pub fn keep_offer(open: &Open, offered: &Offered) -> Result<()> {
    let Some(stored) = stored(offered)? else {
        return Ok(());
    };
    let found = of_folder(&open.view()?, &offered.harness, &offered.folder)?;
    let mut writes = Writes::new(GROUP);
    writes.put(found, stored);
    writes.commit(open)
}

pub fn read_offer(view: &Snapshot, harness: &str, folder: &str) -> Result<Option<Offered>> {
    Ok(of_folder(view, harness, folder)?.map(|row| shown(row.value)))
}

pub fn newest_offer(view: &Snapshot, harness: &str) -> Result<Option<Offered>> {
    let newest = Query::<StoredOffer>::range::<u64>("newest", harness, ..);
    let newest = first(view, &newest)?;
    Ok(newest.map(|row| shown(row.value)))
}
