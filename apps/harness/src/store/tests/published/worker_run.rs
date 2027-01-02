use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::kept::kept;
use super::super::support::{Scratch, flush, open};
use crate::server::event::ToolPatch;
use crate::store::conversation::Save;
use crate::thread::sub_agents::{KeptRun, SubAgent, SubAgentState};
use crate::thread::tool_call::ToolCall;
use crate::thread::tool_call::run::{RunState, WorkerRun};
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::{Content, Transcript};

fn worker(id: &str, script: String) -> ToolPatch {
    serde_json::from_value(json!({
        "id": id,
        "title": "Build",
        "status": "failed",
        "content": [{ "kind": "text", "value": "the report" }],
        "run": { "id": "run-1", "name": "Build", "script": script, "events": [
            { "at": 10, "type": "progress", "step": 0, "done": 0.5, "total": 2, "label": "parts" },
            { "at": 11, "type": "step.start", "step": 1, "parent": 0, "name": "build" },
            { "at": 12, "type": "progress", "step": 1, "done": 1, "total": 3 },
            { "at": 13, "type": "command.start", "command": 1, "parent": 1, "text": "make" },
            { "at": 14, "type": "command.line", "command": 1, "line": "half" },
            { "at": 15, "type": "command.end", "command": 1, "code": -1, "ms": 2, "characters": 4 },
            { "at": 16, "type": "log", "step": 1, "text": "said" },
            { "at": 17, "type": "refused", "parent": 1, "what": "git push", "reason": "denied" },
            { "at": 18, "type": "step.end", "step": 1, "ok": false, "ms": 7, "error": "no" },
            { "at": 19, "type": "end", "state": "failed", "ms": 9, "result": "r", "error": "e" },
        ] },
    }))
    .expect("a patch with a run")
}

fn run_of(content: &Content) -> &WorkerRun {
    match content {
        Content::Tool(tool) => tool.run.as_ref().expect("a run"),
        Content::Text(_) | Content::Plan(_) | Content::Page(_) => panic!("no tool call"),
    }
}

fn sub_agent(tool: ToolCall) -> KeptRun {
    KeptRun {
        about: SubAgent {
            id: "sub-1".to_string(),
            name: "Build".to_string(),
            kind: None,
            state: SubAgentState::Done,
            started: 1,
            ended: Some(2),
            context: None,
            doing: None,
        },
        harness: "claude".to_string(),
        entries: vec![Content::Tool(tool)],
    }
}

#[test]
fn a_worker_run_comes_back_unchanged_from_a_conversation_and_a_sub_agent() {
    // TEST_POINT: R16, a run looks the same after a restart, whether its script is short or long
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let id = store.new_thread("claude", Path::new("/work"));
    store.edit(id, |record| record.started = true);
    let patches = [
        worker("tool-1", "await sh('make')".to_string()),
        worker("tool-2", "x".repeat(200_000)),
    ];
    let runs = patches.clone().map(|patch| ToolCall::new(patch).run);
    let mut transcript = Transcript::default();
    let [short, long] = patches;
    transcript.tool(short.clone());
    transcript.tool(long);
    store.conversations().save(Save {
        thread: id,
        harness: "claude".to_string(),
        folder: PathBuf::from("/work"),
        collected: transcript.collect(),
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: None,
        unsent: None,
        sub_agents: vec![sub_agent(ToolCall::new(short))],
    });
    flush(&store);
    drop(store);

    let kept = kept(&open(&scratch), id);

    let [first, second] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    assert_eq!(run_of(&first.content).items.len(), 4);
    assert_eq!(run_of(&first.content).state, RunState::Failed);
    assert_eq!(Some(run_of(&first.content)), runs[0].as_deref());
    assert_eq!(Some(run_of(&second.content)), runs[1].as_deref());
    let [agent] = &kept.sub_agents[..] else {
        panic!("{} sub-agents", kept.sub_agents.len());
    };
    assert_eq!(Some(run_of(&agent.entries[0])), runs[0].as_deref());
}
