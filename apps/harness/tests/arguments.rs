#[allow(dead_code)]
#[path = "../src/process.rs"]
mod process;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const APP: &str = env!("CARGO_BIN_EXE_aharness");
const USAGE: &str = "usage: aharness [--folder <path>] [--fake [--no-console] [--share <file>]]";

struct Home(PathBuf);

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn refused(name: &str, args: &[&str]) -> String {
    let name = format!("harness-arguments-{}-{name}", std::process::id());
    let home = Home(std::env::temp_dir().join(name));
    fs::create_dir_all(&home.0).expect("a home of its own");
    let ended = process::program(Path::new(APP))
        .args(args)
        .env("HOME", &home.0)
        .env("HARNESS_DATA_DIR", home.0.join("data"))
        .env("SHELL", "/usr/bin/false")
        .stdin(Stdio::null())
        .output()
        .expect("the app");
    assert_eq!(ended.status.code(), Some(2));
    assert!(ended.stdout.is_empty());
    assert!(!home.0.join("data").exists());
    String::from_utf8(ended.stderr).expect("words")
}

#[test]
fn an_argument_nobody_knows_is_named_with_the_usage() {
    let said = refused("unknown", &["--fake", "--nothing"]);
    assert_eq!(said, format!("unknown argument --nothing\n{USAGE}\n"));
}

#[test]
fn a_folder_without_its_path_prints_the_usage() {
    let said = refused("no-path", &["--fake", "--folder"]);
    assert_eq!(said, format!("{USAGE}\n"));
}

#[test]
fn a_folder_that_is_none_is_refused_with_the_reason() {
    let said = refused("missing", &["--fake", "--folder", "/no/such/place"]);
    assert_eq!(said, "/no/such/place is not a folder\n");
    let said = refused("file", &["--fake", "--folder", "/etc/hosts"]);
    assert_eq!(said, "/etc/hosts is not a folder\n");
}
