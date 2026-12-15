use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    App {
        path: String,
    },
    StoreApp {
        aumid: String,
    },
    Url {
        url: String,
    },
    Program {
        path: String,
        args: String,
    },
    Shell {
        line: String,
    },
    #[serde(alias = "nobs_app")]
    SuiteApp {
        dir: String,
        exe: Option<String>,
    },
    Status {
        line: String,
        display: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    App,
    Url,
    Command,
    Suite,
    Status,
}

impl Target {
    pub fn kind(&self) -> Kind {
        match self {
            Target::App { .. } | Target::StoreApp { .. } => Kind::App,
            Target::Url { .. } => Kind::Url,
            Target::Program { .. } | Target::Shell { .. } => Kind::Command,
            Target::SuiteApp { .. } => Kind::Suite,
            Target::Status { .. } => Kind::Status,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub target: Target,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub name: String,
    pub connected: bool,
    pub ids: Vec<String>,
}

#[cfg(test)]
#[path = "item_tests.rs"]
mod tests;
