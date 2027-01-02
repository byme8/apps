mod ask;
mod listen;
#[cfg(test)]
mod tests;

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use flume::Receiver;
use serde::{Deserialize, Serialize};

use crate::state_file;
use crate::store::LAST_SAVES;
use crate::thread::ThreadId;
pub use listen::Asked;

const LOCK: &str = "threads.lock";
const PLACE: &str = "instance.json";
const VERSION: u32 = 1;
const TOKEN_BYTES: usize = 32;
const LONGEST_LINE: u64 = 1024 * 1024;
const REPLY_WAIT: Duration = Duration::from_secs(1);
const BETWEEN_TRIES: Duration = Duration::from_millis(250);
const LONGEST_FREEING: Duration = Duration::from_millis(500);
const BETWEEN_LOOKS: Duration = Duration::from_millis(5);
const LONGEST_TRY: Duration = Duration::from_secs(5);
const LONGEST_QUIT: Duration = LAST_SAVES.saturating_add(LONGEST_TRY);
pub const OPEN_ELSEWHERE: &str = "Harness is already open but does not answer. Its threads are not shown here, and nothing is saved.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Wants {
    Front,
    Window { folder: Option<PathBuf> },
    Threads,
    Message { thread: ThreadId, text: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Activity {
    Idle,
    Working,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub id: ThreadId,
    pub title: String,
    pub folder: PathBuf,
    pub activity: Activity,
    pub used: u64,
}

#[derive(Serialize, Deserialize)]
struct Request {
    version: u32,
    token: String,
    wants: Wants,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reply {
    Done,
    Waits,
    Refused(String),
    Threads(Vec<Listed>),
    NotSupported,
}

#[derive(Serialize, Deserialize)]
struct Place {
    port: u16,
    token: String,
}

pub type Hold = Result<Held, String>;

pub enum Start {
    First(Held),
    Asked,
    Alone(String),
}

pub struct Held {
    data: PathBuf,
    requests: Option<Receiver<Asked>>,
    _lock: File,
}

enum Refused {
    Taken,
    Failed(String),
}

impl Refused {
    fn note(self) -> String {
        match self {
            Self::Taken => OPEN_ELSEWHERE.to_string(),
            Self::Failed(e) => format!(
                "The folder of Harness cannot be written: {e}. Its threads are not shown, and nothing is saved."
            ),
        }
    }
}

fn lock(data: &Path) -> Result<File, Refused> {
    let failed = |e: io::Error| Refused::Failed(e.to_string());
    state_file::private_dir(data).map_err(failed)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    let file = state_file::private_file(&mut options)
        .open(data.join(LOCK))
        .map_err(failed)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(Refused::Taken),
        Err(TryLockError::Error(e)) => Err(failed(e)),
    }
}

fn token() -> io::Result<String> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn hold(data: &Path) -> Hold {
    let end = Instant::now() + LONGEST_FREEING;
    loop {
        match lock(data) {
            Ok(lock) => return Ok(Held::new(lock, data)),
            Err(Refused::Taken) if Instant::now() < end => std::thread::sleep(BETWEEN_LOOKS),
            Err(refused) => return Err(refused.note()),
        }
    }
}

pub fn start(data: &Path, wants: &Wants) -> Start {
    let started = Instant::now();
    loop {
        match lock(data) {
            Ok(lock) => return Start::First(Held::new(lock, data)),
            Err(Refused::Taken) => {}
            Err(refused) => return Start::Alone(refused.note()),
        }
        let reply = ask::ask(&data.join(PLACE), wants);
        if matches!(reply, Ok(Reply::Done)) {
            return Start::Asked;
        }
        let is_quitting = !data.join(PLACE).exists();
        let longest = if is_quitting {
            LONGEST_QUIT
        } else {
            LONGEST_TRY
        };
        let is_over = started.elapsed() >= longest;
        if is_over || matches!(reply, Ok(Reply::NotSupported)) {
            return Start::Alone(Refused::Taken.note());
        }
        std::thread::sleep(BETWEEN_TRIES);
    }
}

impl Held {
    fn new(lock: File, data: &Path) -> Self {
        let requests = listen::listen(&data.join(PLACE));
        if let Err(e) = &requests {
            eprintln!("a second start cannot reach this one: {e}");
        }
        Self {
            data: data.to_path_buf(),
            requests: requests.ok(),
            _lock: lock,
        }
    }

    pub fn requests(&mut self) -> Option<Receiver<Asked>> {
        self.requests.take()
    }

    pub fn stop_listening(&mut self) {
        self.requests = None;
        let _ = fs::remove_file(self.data.join(PLACE));
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.stop_listening();
    }
}
