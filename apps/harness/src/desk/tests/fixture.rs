use serde_json::{Value, json};

use crate::harness::Harness;
use crate::server::event::ConfigOption;
use crate::store::record::{Record, Saved};
use crate::store::tests::support::{Scratch, record};
use crate::thread::ThreadId;

pub const FIRST: &str = "fake";

fn read<T: serde::de::DeserializeOwned>(data: Value) -> T {
    serde_json::from_value(data).expect("data in the server's shape")
}

pub fn saved(scratch: &Scratch, threads: u64, open: &[u64]) -> Saved {
    let project = scratch.file("project");
    let thread = |id| Record {
        harness: FIRST.to_string(),
        folder: project.clone(),
        ..record(id, "")
    };
    Saved {
        next: threads + 1,
        threads: (1..=threads).map(thread).collect(),
        open: open.first().copied().map(ThreadId),
        ..Saved::default()
    }
}

pub fn harness(id: &str, name: &str) -> Harness {
    read(json!({
        "id": id,
        "name": name,
        "colour": "#4f39f6",
        "installCommand": "",
        "signInCommand": "",
        "minVersion": "1.0.0",
        "steering": true,
        "images": true,
        "askingMode": "default",
        "modes": [],
        "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
    }))
}

fn option(id: &str, name: &str, value: &str, offered: &[&str]) -> Value {
    let values = offered
        .iter()
        .map(|offered| json!({ "value": offered.to_lowercase(), "name": offered }));
    let values: Vec<Value> = values.collect();
    json!({ "id": id, "name": name, "value": value, "groups": [{ "values": values }] })
}

pub fn options() -> Vec<ConfigOption> {
    let models = ["Large", "Small", "Tiny"];
    let efforts = ["Low", "Medium", "High"];
    read(json!([
        option("model", "Model", "large", &models),
        option("effort", "Effort", "medium", &efforts),
    ]))
}

pub fn permission(request: u64, command: &str) -> Value {
    json!({ "event": "permission", "data": {
        "request": request,
        "tool": {
            "id": format!("tool-{request}"),
            "title": command,
            "kind": "execute",
            "status": "pending",
            "input": [{ "kind": "command", "value": command }],
        },
        "choices": [
            { "id": "allow", "name": "Yes", "allows": true },
            { "id": "reject", "name": "No", "allows": false },
        ],
    }})
}

pub fn failed(message: &str, session_ended: bool) -> Value {
    json!({ "event": "failed", "data": {
        "kind": "agent",
        "message": message,
        "detail": "",
        "sessionEnded": session_ended,
    }})
}
