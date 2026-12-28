use serde::{Deserialize, Serialize};

use crate::thread::ThreadId;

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
    pub place: Option<WishedPlace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ShownPage {
    pub title: String,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HarnessCall {
    ShowPage(ShownPage),
    CreateThread(Wished),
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
}

impl Called {
    pub fn failed(text: &str) -> Self {
        Self {
            text: text.to_string(),
            failed: true,
            about: None,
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
        }
    }
}
