use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use crate::store::conversation::offers::{self, StoredCommand};

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "offers",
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

#[derive(Layout, Serialize, Deserialize)]
pub struct StoredOption {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub groups: Vec<StoredGroup>,
}

#[derive(Layout, Serialize, Deserialize)]
pub struct StoredGroup {
    pub name: Option<String>,
    pub values: Vec<StoredValue>,
}

#[derive(Layout, Serialize, Deserialize)]
pub struct StoredValue {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
    pub efforts: Option<Vec<String>>,
}

impl From<StoredOffer> for offers::StoredOffer {
    fn from(old: StoredOffer) -> Self {
        Self {
            harness: old.harness,
            folder: old.folder,
            at: old.at,
            options: old.options.into_iter().map(Into::into).collect(),
            commands: old.commands,
        }
    }
}

impl From<StoredOption> for offers::StoredOption {
    fn from(old: StoredOption) -> Self {
        Self {
            id: old.id,
            name: old.name,
            description: old.description,
            groups: old.groups.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<StoredGroup> for offers::StoredGroup {
    fn from(old: StoredGroup) -> Self {
        Self {
            name: old.name,
            values: old.values.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<StoredValue> for offers::StoredValue {
    fn from(old: StoredValue) -> Self {
        Self {
            value: old.value,
            name: old.name,
            description: old.description,
            efforts: old.efforts,
            lacks: Vec::new(),
        }
    }
}
