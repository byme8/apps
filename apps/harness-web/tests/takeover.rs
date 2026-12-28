#![cfg(target_os = "macos")]

#[path = "../src/process.rs"]
#[allow(dead_code)]
mod process;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Output;

const APP: &str = env!("CARGO_BIN_EXE_aharness-web");

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        let name = format!("harness-takeover-{}", std::process::id());
        let room = Self(std::env::temp_dir().join(name));
        fs::create_dir_all(room.data()).expect("a data folder");
        room
    }

    fn data(&self) -> PathBuf {
        self.0.join("harness")
    }

    fn start(&self) -> Output {
        process::program(Path::new(APP))
            .args(["--fake", "--no-console", "--hidden"])
            .env("HOME", self.0.join("home"))
            .env("HARNESS_DATA_DIR", self.data())
            .output()
            .expect("the app")
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("a folder").flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn harness_does_not_start_when_the_copy_cannot_be_made_and_starts_once_it_can() {
    // TEST_POINT: R22, an unfinished copy stops the start, says why and lets go of the folder
    let room = Room::new();
    fs::write(room.data().join("threads.json"), "[]").expect("old threads");
    let unfinished = room.0.join("harness-before-web.partial");
    symlink("/no/such/folder", &unfinished).expect("something in the way");

    let refused = room.start();

    let said = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(refused.status.code(), Some(1), "{said}");
    assert!(said.contains("Harness was not started"), "{said}");
    assert!(
        said.contains("is in the way. Nothing was changed."),
        "{said}"
    );
    assert_eq!(names(&room.data()), ["threads.json", "threads.lock"]);

    fs::remove_file(&unfinished).expect("the way is free");
    let started = room.start();

    let said = String::from_utf8_lossy(&started.stderr);
    assert!(started.status.success(), "{said}");
    let copied = names(&room.0.join("harness-before-web"));
    assert_eq!(copied, ["threads.json"]);
    assert!(room.data().join("before-web.json").is_file());
}
