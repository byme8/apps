use std::fs::{File, OpenOptions, TryLockError};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use super::{places, private_dir, private_file};

const LOCK: &str = "lock";
const BETWEEN_TRIES: Duration = Duration::from_millis(50);
const LONGEST_START: Duration = Duration::from_secs(10);

pub struct Turn {
    _lock: File,
}

pub fn wait_for_turn(state_dir: &Path, root: &Path) -> io::Result<Turn> {
    let mut name = DefaultHasher::new();
    root.hash(&mut name);
    let folder = places(state_dir);
    private_dir(&folder)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    let file = folder.join(format!("{:016x}.{LOCK}", name.finish()));
    let lock = private_file(&mut options).open(file)?;
    let started = Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(Turn { _lock: lock }),
            Err(TryLockError::WouldBlock) if started.elapsed() < LONGEST_START => {
                std::thread::sleep(BETWEEN_TRIES);
            }
            Err(e) => return Err(e.into()),
        }
    }
}
