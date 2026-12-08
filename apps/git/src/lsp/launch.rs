use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::{Value, json};

use super::actor::Msg;
use super::{ServerKind, find, init};
use crate::git::cmd::{Piped, spawn_piped};

pub const TS_MISSING: &str = "TypeScript not found: install typescript";

pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(&'static str, OsString)>,
    pub options: Value,
}

pub fn prepare(kind: ServerKind, root: &Path) -> Option<Launch> {
    let dirs = find::search_dirs();
    let program = find::in_dirs(&dirs, kind.program())?;
    let mut args: Vec<String> = kind.args().iter().map(|a| (*a).to_owned()).collect();
    let mut env = Vec::new();
    if let Some(path) = find::child_path(&dirs, &program) {
        env.push(("PATH", path));
    }
    let options = match kind {
        ServerKind::Rust => init::settings(kind),
        ServerKind::TypeScript => {
            let fallback = find::global_tsserver(&dirs, &program);
            json!({
                "tsserver": { "fallbackPath": fallback },
                "disableAutomaticTypingAcquisition": true,
                "hostInfo": "NoBS Git",
            })
        }
        ServerKind::CSharp => {
            if let Some(root) = find::dotnet_root(&dirs) {
                env.push(("DOTNET_ROOT", root.into_os_string()));
            }
            env.push(("DOTNET_CLI_TELEMETRY_OPTOUT", "1".into()));
            env.push(("DOTNET_NOLOGO", "1".into()));
            if let Some(solution) = find::solution(root) {
                args.push("--solution".into());
                args.push(solution);
            }
            Value::Null
        }
    };
    Some(Launch {
        program,
        args,
        env,
        options,
    })
}

pub fn spawn(launch: &Launch, root: &Path) -> std::io::Result<Piped> {
    spawn_piped(&launch.program, &launch.args, &launch.env, root)
}

pub fn after(to: Sender<Msg>, delay: Duration, msg: Msg) {
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        let _ = to.send(msg);
    });
}

pub fn initialize_error(kind: ServerKind, message: &str) -> String {
    if kind == ServerKind::TypeScript && message.contains("valid TypeScript installation") {
        return TS_MISSING.to_owned();
    }
    format!("initialize failed: {message}")
}
