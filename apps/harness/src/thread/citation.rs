use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use super::cited_message::compose;

pub const BEFORE_EDIT: &str = " before the edit";

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Old,
    New,
}

impl Side {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Old => BEFORE_EDIT,
            Self::New => "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Source {
    Reply {
        #[serde(default)]
        by: Option<String>,
    },
    Diff {
        file: String,
        side: Side,
        first: u32,
        last: u32,
    },
}

impl Source {
    pub fn diff(file: &str, side: Side, first: u32, last: u32) -> Self {
        Self::Diff {
            file: file.replace('\n', " "),
            side,
            first,
            last,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Reply { .. } => "Reply".to_string(),
            Self::Diff {
                file,
                side,
                first,
                last,
            } => {
                let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
                let lines = if first == last {
                    first.to_string()
                } else {
                    format!("{first}\u{2013}{last}")
                };
                format!("{name}:{lines}{}", side.suffix())
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Citation {
    pub quote: String,
    pub comment: String,
    pub source: Source,
}

pub struct Drafted {
    pub id: u64,
    pub citation: Citation,
}

impl Drafted {
    fn new(citation: Citation) -> Self {
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            citation,
        }
    }
}

#[derive(Default)]
pub struct Draft {
    citations: Vec<Drafted>,
}

impl Draft {
    pub fn citations(&self) -> &[Drafted] {
        &self.citations
    }

    pub fn is_empty(&self) -> bool {
        self.citations.is_empty()
    }

    pub fn add(&mut self, citation: Citation) {
        self.citations.push(Drafted::new(citation));
    }

    pub fn give_back(&mut self, refused: Vec<Citation>) {
        self.citations
            .splice(0..0, refused.into_iter().map(Drafted::new));
    }

    pub fn set_comment(&mut self, id: u64, comment: &str) {
        if let Some(drafted) = self.citations.iter_mut().find(|drafted| drafted.id == id) {
            drafted.citation.comment = comment.to_string();
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.citations.retain(|drafted| drafted.id != id);
    }

    pub fn clear(&mut self) {
        self.citations.clear();
    }

    pub fn message(&self, text: &str) -> String {
        let citations: Vec<Citation> = self
            .citations
            .iter()
            .map(|drafted| Citation {
                comment: drafted.citation.comment.trim().to_string(),
                ..drafted.citation.clone()
            })
            .collect();
        let text = if text.trim().is_empty() { "" } else { text };
        compose(&citations, text)
    }
}
