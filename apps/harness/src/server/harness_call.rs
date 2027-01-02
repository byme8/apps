use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::event::FileDiff;
use crate::symbols::Place;
use crate::symbols::edit::Change;
use crate::thread::ThreadId;
use crate::thread::message::How;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct WishedPlace {
    #[serde(default)]
    pub under: Option<ThreadId>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub top: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Wished {
    pub prompt: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub place: Option<WishedPlace>,
    #[serde(skip)]
    pub how: Option<How>,
    #[serde(skip)]
    pub after: Vec<ThreadId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WishedTask {
    pub prompt: String,
    pub how: How,
    #[serde(default)]
    pub thread: Option<ThreadId>,
    #[serde(default)]
    pub after: Vec<ThreadId>,
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReportLabel {
    Ready,
    Decide,
    Check,
    Parked,
    Working,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub label: ReportLabel,
    pub line: String,
    #[serde(default)]
    pub progress: Option<String>,
    #[serde(default)]
    pub is_risky: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ShownPage {
    pub title: String,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub pin: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HarnessCall {
    ShowPage(ShownPage),
    CreateThread(Box<Wished>),
    GiveTask(Box<WishedTask>),
    Report(Report),
    ListAgents,
    StopThread {
        thread: ThreadId,
    },
    SettleThread {
        #[serde(default)]
        thread: Option<ThreadId>,
        #[serde(default)]
        below: Option<bool>,
    },
    ListThreads {
        #[serde(default)]
        from: Option<usize>,
    },
    ReadThread {
        thread: ThreadId,
        #[serde(default)]
        position: Option<u64>,
        #[serde(default)]
        count: Option<usize>,
        #[serde(default)]
        from: Option<usize>,
    },
    SendMessage {
        thread: ThreadId,
        text: String,
    },
    OrganiseThreads {
        threads: Vec<ThreadId>,
        place: WishedPlace,
    },
    CreateGroup {
        name: String,
    },
    EditGroup {
        group: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        notes: Option<String>,
        #[serde(default)]
        revision: Option<u64>,
    },
    Outline {
        #[serde(flatten)]
        place: Place,
        #[serde(default)]
        paths: Vec<String>,
        #[serde(default)]
        from: Option<usize>,
    },
    ReadSymbol {
        #[serde(flatten)]
        place: Place,
        address: String,
        #[serde(default)]
        from: Option<usize>,
    },
    SearchSymbols {
        #[serde(flatten)]
        place: Place,
        query: String,
        #[serde(default)]
        from: Option<usize>,
    },
    SymbolUses {
        #[serde(flatten)]
        place: Place,
        text: String,
        #[serde(default)]
        partial: bool,
        #[serde(default)]
        from: Option<usize>,
    },
    PlanEdit {
        folder: PathBuf,
        changes: Vec<Change>,
    },
    EditSymbols {
        folder: PathBuf,
        changes: Vec<Change>,
        approved: Vec<PathBuf>,
    },
    IndexedFiles {
        folder: PathBuf,
        paths: Vec<PathBuf>,
    },
    SourceFiles {
        folder: PathBuf,
    },
    KeepSources {
        folder: PathBuf,
        run: String,
    },
    CompareSources {
        run: String,
    },
    RunEnded {
        #[serde(default)]
        run: Option<String>,
        name: String,
        report: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct About {
    pub thread: ThreadId,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Called {
    pub text: String,
    pub failed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<About>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FileDiff>,
}

impl Called {
    pub fn failed(text: &str) -> Self {
        Self {
            text: text.to_string(),
            failed: true,
            about: None,
            files: Vec::new(),
        }
    }
}

impl From<Result<String, String>> for Called {
    fn from(answer: Result<String, String>) -> Self {
        let failed = answer.is_err();
        Self {
            text: answer.unwrap_or_else(|problem| problem),
            failed,
            about: None,
            files: Vec::new(),
        }
    }
}
