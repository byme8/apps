use std::path::Path;
use std::process::{Command, Stdio};

use crate::item::Target;

pub enum Outcome {
    Opened,
    #[allow(dead_code)]
    Cancelled,
    Failed(String),
}

pub fn run(target: &Target) -> flume::Receiver<Outcome> {
    let target = target.clone();
    let (tx, rx) = flume::bounded(1);
    let failed = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("launch".into())
        .spawn(move || tx.send(execute(&target)).ok());
    if let Err(e) = spawned {
        failed.send(Outcome::Failed(e.to_string())).ok();
    }
    rx
}

fn home_dir() -> Option<String> {
    std::env::var("HOME").ok().filter(|d| !d.is_empty())
}

fn execute(target: &Target) -> Outcome {
    let spawn = match target {
        Target::App { path } => Command::new("open").arg(path).spawn(),
        Target::StoreApp { aumid } => Command::new("open").arg(aumid).spawn(),
        Target::Url { url } => Command::new("open").arg(url).spawn(),
        Target::Program { path, args } => {
            if path.ends_with(".app") {
                let mut cmd = Command::new("open");
                cmd.arg("-a").arg(path);
                if !args.trim().is_empty() {
                    cmd.arg("--args").args(args.split_whitespace());
                }
                cmd.spawn()
            } else {
                let mut cmd = Command::new(path);
                if let Some(dir) = Path::new(path).parent().filter(|d| d.is_dir()) {
                    cmd.current_dir(dir);
                }
                if !args.trim().is_empty() {
                    cmd.args(args.split_whitespace());
                }
                cmd.spawn()
            }
        }
        Target::SuiteApp { exe: Some(exe), .. } => Command::new(exe).spawn(),
        Target::SuiteApp { dir, exe: None } => {
            let dev = Path::new(dir).join("tools").join("dev.ts").is_file();
            let run = if dev {
                "bun tools/dev.ts run"
            } else {
                "cargo run"
            };
            let escaped = dir.replace('"', "\\\"");
            let script = format!(
                "tell application \"Terminal\" to do script \"cd \\\"{escaped}\\\" && {run}\""
            );
            Command::new("osascript").arg("-e").arg(script).spawn()
        }
        Target::Shell { line } | Target::Status { line, .. } => {
            let mut cmd = Command::new("/bin/sh");
            cmd.arg("-c")
                .arg(line)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Some(home) = home_dir() {
                cmd.current_dir(home);
            }
            cmd.spawn()
        }
    };
    match spawn {
        Ok(_) => Outcome::Opened,
        Err(e) => Outcome::Failed(e.to_string()),
    }
}
