use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use image::{ImageFormat, RgbaImage};

use crate::store::Store;
use crate::store::record::Record;
use crate::store::standing::{Placing, Standing};
use crate::thread::ThreadId;
use crate::thread::unsent::Unsent;

const PREFIX: &str = "harness-store-test-";
const LONGEST: Duration = Duration::from_secs(20);

static MADE: AtomicU32 = AtomicU32::new(0);

pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new() -> Self {
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("{PREFIX}{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).expect("a folder of the test's own");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.file(name)).expect("a file the test expects")
    }

    pub fn write(&self, name: &str, text: &str) {
        std::fs::write(self.file(name), text).expect("a file of the test's own");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let own = self.0.starts_with(std::env::temp_dir())
            && self
                .0
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(PREFIX));
        if own {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

pub fn png() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let image = RgbaImage::new(4, 4);
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("an encoded picture");
    bytes.into_inner()
}

pub fn record(id: u64, folder: &str) -> Record {
    Record {
        id: ThreadId(id),
        harness: "claude".to_string(),
        folder: PathBuf::from(folder),
        session: Some(format!("session-{id}")),
        title: Some(format!("Thread {id}")),
        started: true,
        settled: false,
        unseen: false,
        group: None,
        created: id,
        used: id,
        picks: Default::default(),
        unsent: Unsent::default(),
        parent: None,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: false,
        notes_seen: None,
        mode_due: None,
        standing: Standing::Reply,
        line: String::new(),
        since: id,
        placing: Placing::default(),
        has_talked: id.is_multiple_of(2),
        is_main: false,
        task: None,
        briefing: Default::default(),
    }
}

pub fn open(scratch: &Scratch) -> Store {
    let mut store = Store::open(scratch.path().to_path_buf(), None);
    assert!(store.wait_for_list(LONGEST));
    store
}

pub fn flush(store: &Store) {
    assert!(store.conversations().flush(LONGEST));
}
