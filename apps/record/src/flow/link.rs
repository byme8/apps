use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Filter, voice};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "link", rename_all = "snake_case")]
pub enum Link {
    #[default]
    Plain,
    Voice {
        filters: Vec<Filter>,
    },
    File {
        path: PathBuf,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Changes {
    pub filters: Vec<Filter>,
    pub base: Vec<Filter>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flow {
    #[serde(flatten)]
    pub link: Link,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<Changes>,
}

impl Flow {
    pub fn voice() -> Self {
        Self {
            link: Link::Voice { filters: voice() },
            changes: None,
        }
    }

    pub fn file(path: PathBuf) -> Self {
        Self {
            link: Link::File { path },
            changes: None,
        }
    }

    pub fn is_plain(&self) -> bool {
        self.link == Link::Plain && self.changes.is_none()
    }

    pub fn outdated(&self) -> bool {
        matches!(&self.link, Link::Voice { filters } if *filters != voice())
    }

    pub fn set_filters(&mut self, filters: Vec<Filter>, linked: &[Filter]) {
        if filters == linked {
            self.changes = None;
            return;
        }
        let base = match self.changes.take() {
            Some(changes) => changes.base,
            None => linked.to_vec(),
        };
        self.changes = Some(Changes { filters, base });
    }
}
