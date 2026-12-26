use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::harness::Harness;
use crate::server::event::ConfigOption;
use crate::store::record::{Record, Saved};
use crate::store::{Store, list_in};
use crate::thread::ThreadId;

const PREFIX: &str = "harness-e2e-";
const LONGEST_OPENING: Duration = Duration::from_secs(20);

static MADE: AtomicU32 = AtomicU32::new(0);

pub struct Folder(PathBuf);

impl Folder {
    pub fn new(saved: &Saved) -> Self {
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("{PREFIX}{}-{number}", std::process::id());
        let folder = Self(std::env::temp_dir().join(name));
        std::fs::create_dir_all(folder.data()).expect("a folder of the test's own");
        folder.save(saved);
        folder
    }

    pub fn save(&self, saved: &Saved) {
        let mut store = Store::open(self.data(), None);
        assert!(store.wait_for_list(LONGEST_OPENING));
        store.put(saved.clone());
        assert!(store.end(), "saved threads that are not written");
    }

    pub fn data(&self) -> PathBuf {
        self.0.join("data")
    }

    pub fn work(&self) -> PathBuf {
        self.0.join("work")
    }

    pub fn write(&self, name: &str) {
        std::fs::create_dir_all(self.work()).expect("the working folder");
        std::fs::write(self.work().join(name), name).expect("a file of the test's own");
    }

    pub fn saved(&self) -> Saved {
        list_in(&self.data())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let is_own = |name: &std::ffi::OsStr| name.to_string_lossy().starts_with(PREFIX);
        let is_in_temp = self.0.parent() == Some(std::env::temp_dir().as_path());
        if is_in_temp && self.0.file_name().is_some_and(is_own) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

pub fn thread(id: u64, folder: &Path) -> Record {
    Record {
        id: ThreadId(id),
        harness: "fake".to_string(),
        folder: folder.to_path_buf(),
        session: Some(format!("session-{id}")),
        title: Some(format!("Thread {id}")),
        started: true,
        settled: false,
        unseen: false,
        group: None,
        created: id,
        used: id,
        picks: Default::default(),
        unsent: Default::default(),
        parent: None,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: false,
        notes_seen: None,
    }
}

pub fn saved(threads: u64, tabs: &[u64]) -> Saved {
    let folder = std::env::temp_dir().join("harness-e2e-project");
    Saved {
        next: threads + 1,
        threads: (1..=threads).map(|id| thread(id, &folder)).collect(),
        open: tabs.first().copied().map(ThreadId),
        ..Saved::default()
    }
}

fn read<T: serde::de::DeserializeOwned>(data: Value) -> T {
    serde_json::from_value(data).expect("data in the server's shape")
}

pub fn harnesses() -> Vec<Harness> {
    read(json!([{
        "id": "fake",
        "name": "Fake agent",
        "installCommand": "",
        "signInCommand": "",
        "minVersion": "1.0.0",
        "steering": true,
        "images": true,
        "askingMode": "default",
        "modes": [],
        "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
    }]))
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

pub fn question(request: u64, texts: &[&str]) -> Value {
    let choice = |label: &str| json!({ "label": label, "description": "" });
    let asked = |text: &&str| {
        json!({
            "header": "Choice",
            "text": text,
            "multiple": false,
            "choices": [choice("First"), choice("Second")],
        })
    };
    let questions: Vec<Value> = texts.iter().map(asked).collect();
    json!({ "event": "question", "data": {
        "request": request,
        "tool": { "id": format!("tool-{request}"), "title": "Ask", "kind": "question" },
        "questions": questions,
    }})
}

pub fn text(text: &str) -> Value {
    json!({ "event": "text", "data": { "messageId": null, "text": text } })
}

pub fn read_tool(id: &str, path: &str, status: &str, shown: &str) -> Value {
    json!({ "event": "tool", "data": {
        "id": id,
        "title": format!("Read {path}"),
        "kind": "read",
        "status": status,
        "paths": [path],
        "content": [{ "kind": "text", "value": shown }],
    }})
}

pub fn ended(reason: &str) -> Value {
    json!({ "event": "turnEnded", "data": { "reason": reason } })
}
