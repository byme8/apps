use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use rust_database::Snapshot;

use super::header::is_cut_off;
use super::{FILE, Open};
use crate::state_file;

const LOCK: &str = "harness.db.lock";
const MAGIC: &[u8] = b"redb\x1A\x0A\xA9\x0D\x0A";
const HELD: &str = "Database already open";
const LONGEST_FREEING: Duration = Duration::from_millis(500);
const BETWEEN_LOOKS: Duration = Duration::from_millis(5);
const DAMAGED: &str = "DB corrupted";
const OLDER: [&str; 2] = ["migration required", "pending migrations"];
const NEWER: [&str; 7] = [
    "Expected file format version",
    "Manual upgrade required",
    "fields changed without a new version",
    "register it or retire it",
    "cannot read record version",
    "does not declare that it reads",
    "ran on this file but is not declared here",
];
const OF_NEWER: &str = "harness.db was written by a newer version of Harness. Its threads are not shown, and nothing is saved.";

pub struct Place<T> {
    pub opened: Option<(Open, T)>,
    pub note: Option<String>,
    pub is_whole: bool,
}

enum Refusal {
    Damaged,
    Newer,
    Other(String),
}

type Look<T> = fn(&Snapshot) -> rust_database::Result<T>;

impl<T> Place<T> {
    fn off(note: String) -> Self {
        Self {
            opened: None,
            note: Some(note),
            is_whole: false,
        }
    }

    pub fn at(folder: &Path, look: Look<T>) -> Self {
        let path = folder.join(FILE);
        let is_whole = path.exists() && !state_file::has_set_aside(&path);
        match judge(folder).and_then(|()| open(folder, look)) {
            Ok(opened) => Self {
                opened: Some(opened),
                note: None,
                is_whole,
            },
            Err(Refusal::Damaged) => start_anew(folder, look),
            Err(Refusal::Newer) => Self::off(OF_NEWER.to_string()),
            Err(Refusal::Other(e)) => not_opened(&e),
        }
    }
}

fn not_opened<T>(e: &str) -> Place<T> {
    let e = e.trim_end_matches('.');
    Place::off(format!(
        "{FILE} could not be opened: {e}. Its threads are not shown, and nothing is saved."
    ))
}

fn start_anew<T>(folder: &Path, look: Look<T>) -> Place<T> {
    let bad = match state_file::set_aside(&folder.join(FILE)) {
        Ok(bad) => bad,
        Err(e) => return not_opened(&format!("it is damaged and could not be set aside: {e}")),
    };
    let note = format!("{FILE} was damaged. It was set aside as {bad}");
    match open(folder, look) {
        Ok(opened) => Place {
            opened: Some(opened),
            note: Some(format!("{note}, and Harness started a new one.")),
            is_whole: false,
        },
        Err(_) => Place::off(format!(
            "{note}, but a new one could not be started. Nothing is saved."
        )),
    }
}

fn judge(folder: &Path) -> Result<(), Refusal> {
    let of_file = |e: io::Error| Refusal::Other(e.to_string());
    let path = folder.join(FILE);
    state_file::make_private(folder, FILE).map_err(of_file)?;
    if is_cut_off(&path).map_err(of_file)? {
        return Err(Refusal::Damaged);
    }
    check_magic(&path)?;
    let mut lock = OpenOptions::new();
    lock.write(true).create(true).truncate(false);
    let lock = state_file::private_file(&mut lock).open(folder.join(LOCK));
    lock.map(drop).map_err(of_file)
}

fn check_magic(path: &Path) -> Result<(), Refusal> {
    let mut head = [0; MAGIC.len()];
    match File::open(path).and_then(|mut file| file.read_exact(&mut head)) {
        Ok(()) if head == MAGIC => Ok(()),
        Ok(()) => Err(Refusal::Damaged),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Refusal::Other(e.to_string())),
    }
}

fn when_free(folder: &Path) -> rust_database::Result<Open> {
    let end = Instant::now() + LONGEST_FREEING;
    loop {
        match Open::at(folder) {
            Err(e) if e.to_string().contains(HELD) && Instant::now() < end => sleep(BETWEEN_LOOKS),
            opened => return opened,
        }
    }
}

fn open<T>(folder: &Path, look: Look<T>) -> Result<(Open, T), Refusal> {
    let opening = || {
        let open = when_free(folder)?;
        let seen = look(&open.view()?)?;
        rust_database::Result::Ok((open, seen))
    };
    let opened = match catch_unwind(AssertUnwindSafe(opening)) {
        Ok(Ok(opened)) => opened,
        Ok(Err(e)) => return Err(refusal(e.to_string())),
        Err(_) => return Err(Refusal::Other("its contents make no sense".to_string())),
    };
    let private = state_file::make_private(folder, FILE);
    private.map_err(|e| Refusal::Other(e.to_string()))?;
    Ok(opened)
}

pub fn is_of_older_layout(folder: &Path) -> Result<bool, String> {
    let path = folder.join(FILE);
    if !path.is_file() {
        return Ok(false);
    }
    let unknown = |refused| match refused {
        Refusal::Damaged | Refusal::Newer => Ok(false),
        Refusal::Other(e) => Err(e),
    };
    if let Err(refused) = judge(folder) {
        return unknown(refused);
    }
    let opening = || Open::builder().open(path).map(drop);
    match catch_unwind(AssertUnwindSafe(opening)) {
        Ok(Err(e)) if OLDER.iter().any(|older| e.to_string().contains(older)) => Ok(true),
        Ok(Err(e)) => unknown(refusal(e.to_string())),
        Ok(Ok(())) | Err(_) => Ok(false),
    }
}

pub fn reopen(folder: &Path) -> Result<Open, String> {
    match open(folder, |_| Ok(())) {
        Ok((open, ())) => Ok(open),
        Err(Refusal::Damaged) => Err(format!("{FILE} is damaged")),
        Err(Refusal::Newer) => Err(format!("{FILE} was written by a newer version")),
        Err(Refusal::Other(e)) => Err(e),
    }
}

fn refusal(e: String) -> Refusal {
    if NEWER.iter().any(|newer| e.contains(newer)) {
        Refusal::Newer
    } else if e.contains(DAMAGED) {
        Refusal::Damaged
    } else {
        Refusal::Other(e)
    }
}
