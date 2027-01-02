use std::collections::HashMap;

use rust_database::{Entity, Layout, Query, Result, Snapshot};
use serde::{Deserialize, Serialize};

use super::all;
use super::content::{Body, StoredContent, StoredDelivery, StoredToolBody};
use super::convert::{into_each, stored_speaker};
use super::entities::Piece;
use super::first;
use super::load::content;
use super::save::{cut, stored_page, stored_tool};
use super::writes::Writes;
use crate::thread::sub_agents::{KeptRun, SubAgent, SubAgentState};
use crate::thread::transcript::{Content, Speaker};

#[derive(Layout, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoredRunState {
    Done,
    Failed,
    Stopped,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "sub_agents", unique(of_agent = (thread, agent)))]
pub struct StoredRun {
    pub thread: u64,
    pub agent: String,
    pub harness: String,
    pub name: String,
    pub kind: Option<String>,
    pub state: StoredRunState,
    pub started: u64,
    pub ended: Option<u64>,
    pub context: Option<u64>,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "sub_agent_pieces", ascending(by_agent = (thread, agent, start)))]
pub struct RunPiece {
    pub thread: u64,
    pub agent: String,
    pub start: u64,
    pub text: String,
}

#[derive(Serialize, Deserialize)]
pub struct Step {
    content: StoredContent,
    text: String,
}

impl From<SubAgentState> for StoredRunState {
    fn from(state: SubAgentState) -> Self {
        match state {
            SubAgentState::Done => Self::Done,
            SubAgentState::Failed => Self::Failed,
            SubAgentState::Working | SubAgentState::Stopped => Self::Stopped,
        }
    }
}

impl From<StoredRunState> for SubAgentState {
    fn from(state: StoredRunState) -> Self {
        match state {
            StoredRunState::Done => Self::Done,
            StoredRunState::Failed => Self::Failed,
            StoredRunState::Stopped => Self::Stopped,
        }
    }
}

fn step(content: &Content) -> Result<Step> {
    let (content, text) = match content {
        Content::Text(text) if text.speaker == Speaker::User => {
            let asked = StoredContent::User {
                delivery: StoredDelivery::Delivered,
                message: None,
                is_steered: false,
                from: None,
                how: None,
            };
            (asked, text.text.clone())
        }
        Content::Text(text) => {
            let said = StoredContent::Said {
                by: stored_speaker(text.speaker)?,
                message_id: text.message_id.clone(),
            };
            (said, text.text.clone())
        }
        Content::Tool(tool) => {
            let body = Body::Inline(StoredToolBody::from(tool));
            (stored_tool(tool, body), String::new())
        }
        Content::Plan(steps) => (StoredContent::Plan(into_each(steps.clone())), String::new()),
        Content::Page(page) => (stored_page(page), String::new()),
    };
    Ok(Step { content, text })
}

pub fn write(view: &Snapshot, writes: &mut Writes, thread: u64, run: &KeptRun) -> Result<()> {
    let about = &run.about;
    let agent = &about.id;
    let old = Query::<RunPiece>::range::<u64>("by_agent", (thread, agent), ..);
    writes.delete_all(all(view, old)?);
    let steps: Vec<Step> = run.entries.iter().map(step).collect::<Result<_>>()?;
    for (start, piece) in cut(&serde_json::to_string(&steps)?) {
        writes.create(RunPiece {
            thread,
            agent: agent.clone(),
            start: start as u64,
            text: piece.to_string(),
        });
    }
    let found = first(view, &Query::equal("of_agent", (thread, agent)))?;
    let stored = StoredRun {
        thread,
        agent: agent.clone(),
        harness: run.harness.clone(),
        name: about.name.clone(),
        kind: about.kind.clone(),
        state: about.state.into(),
        started: about.started,
        ended: about.ended,
        context: about.context,
    };
    writes.put(found, stored);
    Ok(())
}

fn entries(thread: u64, steps: Vec<Step>) -> Result<Vec<Content>> {
    let entries = (1..).zip(steps).map(|(entry, Step { content: of, text })| {
        let has_text = !matches!(
            of,
            StoredContent::Tool { .. } | StoredContent::Plan(_) | StoredContent::Page { .. }
        );
        let piece = has_text.then_some(Piece {
            thread,
            entry,
            generation: 0,
            start: 0,
            text,
        });
        content(entry, of, piece.into_iter().collect(), Vec::new())
    });
    entries.collect()
}

pub fn read(view: &Snapshot, thread: u64) -> Result<Vec<KeptRun>> {
    let mut pieces: HashMap<String, Vec<RunPiece>> = HashMap::new();
    for row in all(view, Query::<RunPiece>::group(thread))? {
        let of_agent = pieces.entry(row.value.agent.clone()).or_default();
        of_agent.push(row.value);
    }
    let mut runs = Vec::new();
    for row in all(view, Query::<StoredRun>::group(thread))? {
        let run = row.value;
        let mut written = pieces.remove(&run.agent).unwrap_or_default();
        written.sort_by_key(|piece| piece.start);
        let text: String = written.into_iter().map(|piece| piece.text).collect();
        runs.push(KeptRun {
            entries: entries(thread, serde_json::from_str(&text)?)?,
            harness: run.harness,
            about: SubAgent {
                id: run.agent,
                name: run.name,
                kind: run.kind,
                state: run.state.into(),
                started: run.started,
                ended: run.ended,
                context: run.context,
                doing: None,
            },
        });
    }
    Ok(runs)
}
