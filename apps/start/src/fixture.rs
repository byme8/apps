use std::sync::OnceLock;

use crate::commands::Store;
use crate::env_vars::Var;
use crate::item::{Item, Target};

const SWITCH: &str = "NOBS_FIXTURE";
pub const CLOCK: f64 = 1_000.0;

const COMMANDS: &str = r#"{
  "commands": [
    { "name": "Project notes", "target": { "kind": "url", "url": "https://example.invalid/notes" } },
    { "name": "Build release", "target": { "kind": "shell", "line": "cargo build --release" } },
    { "name": "Disk free", "target": { "kind": "status", "line": "df -h /", "display": "last_line" } }
  ]
}"#;

const APPS: [&str; 8] = [
    "Calculator",
    "Calendar",
    "Mail",
    "Maps",
    "Music",
    "Notes",
    "Photos",
    "Terminal",
];

pub fn active() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var(SWITCH).is_ok_and(|v| v == "1"))
}

pub fn store() -> Store {
    serde_json::from_str(COMMANDS).unwrap_or_default()
}

pub fn apps() -> Vec<Item> {
    APPS.iter()
        .map(|name| Item {
            name: (*name).to_owned(),
            target: Target::App {
                path: format!("/Applications/{name}.app"),
            },
        })
        .collect()
}

fn vars(pairs: &[(&str, &str)]) -> Vec<Var> {
    pairs
        .iter()
        .map(|(name, value)| Var {
            name: (*name).to_owned(),
            value: (*value).to_owned(),
        })
        .collect()
}

pub fn env_vars() -> Option<(Vec<Var>, Vec<Var>)> {
    active().then(|| {
        let user = vars(&[
            ("EDITOR", "nvim"),
            ("GOPATH", "/Users/demo/go"),
            ("RUST_LOG", "info"),
        ]);
        let system = vars(&[
            ("HOME", "/Users/demo"),
            ("LANG", "en_US.UTF-8"),
            ("SHELL", "/bin/zsh"),
            ("TMPDIR", "/tmp"),
        ]);
        (user, system)
    })
}
