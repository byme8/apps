use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ui_kit_gpui::app_dirs;

use super::{Harness, HarnessThread, Taken, ThreadState, folder_name};

pub struct NobsHarness;

pub const NAME: &str = "Harness";

const DATA: &str = "HARNESS_DATA_DIR";
const DATA_FOLDER: &str = "harness";
const PLACE: &str = "instance.json";
const VERSION: u32 = 1;
const LONGEST_REQUEST: usize = 1024 * 1024;
const LONGEST_REPLY: u64 = 16 * 1024 * 1024;
const REPLY_WAIT: Duration = Duration::from_secs(3);
const NOT_OPEN: &str = "it is not open. Open it, then cite again.";
const SILENT: &str = "it is open but does not answer";
const TOO_OLD: &str = "this version cannot be reached from Git. Update it.";
const TOO_LONG: &str = "the message is too long. Cite fewer lines.";

#[derive(Deserialize)]
struct Place {
    port: u16,
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Wants<'a> {
    Threads,
    Message { thread: u64, text: &'a str },
}

#[derive(Serialize)]
struct Request<'a> {
    version: u32,
    token: &'a str,
    wants: Wants<'a>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Activity {
    Idle,
    Working,
    Waiting,
}

#[derive(Deserialize)]
struct Listed {
    id: u64,
    title: String,
    folder: PathBuf,
    activity: Activity,
    used: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Reply {
    Done,
    Waits,
    Refused(String),
    Threads(Vec<Listed>),
    NotSupported,
}

fn data() -> Option<PathBuf> {
    std::env::var_os(DATA)
        .filter(|chosen| !chosen.is_empty())
        .map(PathBuf::from)
        .or_else(|| app_dirs::app(DATA_FOLDER))
}

fn exchange(mut stream: &TcpStream, line: &str) -> io::Result<Reply> {
    stream.set_write_timeout(Some(REPLY_WAIT))?;
    stream.set_read_timeout(Some(REPLY_WAIT))?;
    stream.write_all(line.as_bytes())?;
    let mut said = String::new();
    BufReader::new(stream.take(LONGEST_REPLY)).read_line(&mut said)?;
    Ok(serde_json::from_str(&said)?)
}

fn ask(wants: Wants) -> Result<Reply, String> {
    let place = data().ok_or(NOT_OPEN)?.join(PLACE);
    let place = std::fs::read(place).map_err(|_| NOT_OPEN)?;
    let Place { port, token } = serde_json::from_slice(&place).map_err(|_| SILENT)?;
    let request = Request {
        version: VERSION,
        token: &token,
        wants,
    };
    let mut line = serde_json::to_string(&request).map_err(|e| e.to_string())?;
    line.push('\n');
    if line.len() > LONGEST_REQUEST {
        return Err(TOO_LONG.into());
    }
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let stream = TcpStream::connect_timeout(&address, REPLY_WAIT).map_err(|_| NOT_OPEN)?;
    match exchange(&stream, &line).map_err(|_| SILENT)? {
        Reply::NotSupported => Err(TOO_OLD.into()),
        Reply::Refused(why) => Err(why),
        reply => Ok(reply),
    }
}

fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn placed(listed: Vec<Listed>, repos: &[PathBuf]) -> Vec<HarnessThread> {
    let repos: Vec<(PathBuf, &PathBuf)> = repos.iter().map(|repo| (real(repo), repo)).collect();
    let in_repo = |thread: Listed| {
        let folder = real(&thread.folder);
        let (_, repo) = repos
            .iter()
            .filter(|(root, _)| folder.starts_with(root))
            .max_by_key(|(root, _)| root.components().count())?;
        Some(HarnessThread {
            harness: NAME,
            id: thread.id.to_string(),
            title: thread.title,
            state: match thread.activity {
                Activity::Idle => ThreadState::Idle,
                Activity::Working => ThreadState::Running,
                Activity::Waiting => ThreadState::Waiting,
            },
            project: folder_name(repo),
            updated: i64::try_from(thread.used / 1000).ok(),
        })
    };
    listed.into_iter().filter_map(in_repo).collect()
}

impl Harness for NobsHarness {
    fn name(&self) -> &'static str {
        NAME
    }

    fn available(&self) -> bool {
        data().is_some_and(|data| data.is_dir())
    }

    fn threads(&self, repos: &[PathBuf]) -> Result<Vec<HarnessThread>, String> {
        match ask(Wants::Threads)? {
            Reply::Threads(listed) => Ok(placed(listed, repos)),
            _ => Err(SILENT.into()),
        }
    }

    fn send(&self, thread: &str, message: &str) -> Result<Taken, String> {
        let thread = thread.parse().map_err(|_| "the thread is not known")?;
        let text = message.trim_end();
        match ask(Wants::Message { thread, text })? {
            Reply::Done => Ok(Taken::Sent),
            Reply::Waits => Ok(Taken::Waits),
            _ => Err(SILENT.into()),
        }
    }
}
