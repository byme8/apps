use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::AGENT;
use super::conversation::{EntryContent, SaidBy, said};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "pieces", ascending(by_entry = (thread, entry)))]
pub struct Piece {
    thread: u64,
    entry: u64,
    generation: u32,
    start: u64,
    text: String,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "pictures", ascending(by_entry = (thread, entry)))]
pub struct Picture {
    thread: u64,
    entry: u64,
    number: u32,
    #[index]
    file: String,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "sessions", unique(of_harness = (thread, harness)))]
pub struct Session {
    thread: u64,
    harness: String,
    session: String,
    mark: Option<String>,
    sent: Vec<String>,
    seen: u64,
}

#[derive(Layout, Serialize, Deserialize)]
struct Range {
    from: u64,
    to: u64,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "topics", unique(of_thread = (thread, number)))]
pub struct Topic {
    thread: u64,
    number: u32,
    title: String,
    mention: String,
    is_finished: bool,
    builds_on: Vec<u32>,
    text: String,
    ranges: Vec<Range>,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum Got {
    Whole,
    Text,
    Mention,
    Counted,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "context_parts", ascending(by_entry = (thread, entry)))]
pub struct Part {
    thread: u64,
    entry: u64,
    number: u32,
    title: String,
    ranges: Vec<Range>,
    got: Got,
    text: String,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum RunState {
    Done,
    Failed,
    Stopped,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "sub_agents", unique(of_agent = (thread, agent)))]
pub struct Run {
    thread: u64,
    agent: String,
    harness: String,
    name: String,
    kind: Option<String>,
    state: RunState,
    started: u64,
    ended: Option<u64>,
    context: Option<u64>,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "sub_agent_pieces", ascending(by_agent = (thread, agent, start)))]
pub struct RunPiece {
    thread: u64,
    agent: String,
    start: u64,
    text: String,
}

#[derive(Serialize)]
struct RunStep {
    content: EntryContent,
    text: String,
}

pub fn pieces(thread: u64) -> impl Iterator<Item = Piece> {
    let texts = [
        (1, "What is new?"),
        (2, "A thought"),
        (3, "An answer"),
        (6, "Sent topics"),
        (7, "Sent notes"),
    ];
    texts.into_iter().map(move |(entry, text)| Piece {
        thread,
        entry,
        generation: 0,
        start: 0,
        text: text.to_string(),
    })
}

pub fn picture(thread: u64) -> Picture {
    Picture {
        thread,
        entry: 1,
        number: 0,
        file: "3-1.png".to_string(),
    }
}

pub fn session(thread: u64) -> Session {
    Session {
        thread,
        harness: AGENT.to_string(),
        session: "session-1".to_string(),
        mark: Some("mark-1".to_string()),
        sent: vec!["sent-1".to_string()],
        seen: 6,
    }
}

pub fn topic(thread: u64) -> Topic {
    Topic {
        thread,
        number: 1,
        title: "Export".to_string(),
        mention: "The export".to_string(),
        is_finished: true,
        builds_on: vec![2],
        text: "All of the export".to_string(),
        ranges: vec![Range { from: 1, to: 3 }],
    }
}

pub fn part(thread: u64) -> Part {
    Part {
        thread,
        entry: 6,
        number: 1,
        title: "Export".to_string(),
        ranges: vec![Range { from: 1, to: 3 }],
        got: Got::Mention,
        text: "The export".to_string(),
    }
}

pub fn run(thread: u64) -> Run {
    Run {
        thread,
        agent: "sub-1".to_string(),
        harness: AGENT.to_string(),
        name: "Find it".to_string(),
        kind: Some("general-purpose".to_string()),
        state: RunState::Failed,
        started: 1_000,
        ended: Some(43_000),
        context: Some(16_902),
    }
}

pub fn run_piece(thread: u64) -> RunPiece {
    let steps = [RunStep {
        content: said(SaidBy::Agent),
        text: "Found it".to_string(),
    }];
    RunPiece {
        thread,
        agent: "sub-1".to_string(),
        start: 0,
        text: serde_json::to_string(&steps).expect("steps in the shape of the last build"),
    }
}
