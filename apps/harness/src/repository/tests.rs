use std::path::{Path, PathBuf};

use super::{Changes, read, web};
use crate::process;

const PREFIX: &str = "harness-repository-test-";
const INNER: &str = "HARNESS_TEST_REPOSITORY";
const TEST: &str = "repository::tests::the_branch_and_the_changes_of_a_scratch_repository_are_read";
const NO_CONFIG: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let name = format!("{PREFIX}{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).expect("a folder of the test's own");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let is_own = self.0.starts_with(std::env::temp_dir())
            && self
                .0
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX));
        if is_own {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn run_again_without_the_users_config(folder: &Path) {
    let own = std::env::current_exe().expect("the test binary");
    let ran = process::program(&own)
        .args(["--exact", TEST])
        .env(INNER, folder)
        .env("HOME", folder)
        .env("GIT_CONFIG_GLOBAL", NO_CONFIG)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("the test binary runs");
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{said}");
}

fn git(folder: &Path, args: &[&str]) {
    let ran = process::program(Path::new("git"))
        .current_dir(folder)
        .args(["-c", "user.name=Test", "-c", "user.email=test@localhost"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(ran.status.success(), "git {args:?}");
}

#[test]
fn the_branch_and_the_changes_of_a_scratch_repository_are_read() {
    // TEST_POINT: the details card tells the branch and the changes as git has them
    let Some(folder) = std::env::var_os(INNER).map(PathBuf::from) else {
        let scratch = Scratch::new();
        run_again_without_the_users_config(&scratch.0);
        return;
    };
    let write = |name: &str, text: &str| {
        std::fs::write(folder.join(name), text).expect("a file of the test's own");
    };
    git(&folder, &["init", "--quiet", "--initial-branch=work"]);
    write("kept.txt", "one\ntwo\n");
    git(&folder, &["add", "kept.txt"]);
    git(&folder, &["commit", "--quiet", "-m", "first"]);
    write("kept.txt", "one\nchanged\nthree\n");
    write("new.txt", "new\n");
    git(
        &folder,
        &[
            "remote",
            "add",
            "origin",
            "git@github.com:someone/thing.git",
        ],
    );

    let found = read(&folder).expect("a repository");

    assert_eq!(found.branch, "work");
    let changes = Changes {
        files: 2,
        added: 2,
        removed: 1,
    };
    assert_eq!(found.changes, changes);
    let page = found.web.expect("a web page");
    assert_eq!(page.url, "https://github.com/someone/thing");
}

#[test]
fn a_remote_address_becomes_a_web_address_without_its_credentials() {
    // TEST_POINT: a token in a remote must never reach the browser or the screen
    let addresses = [
        "git@github.com:someone/thing.git",
        "ssh://git@github.com:22/someone/thing.git",
        "https://github.com/someone/thing",
        "https://user:secret-token@github.com/someone/thing.git",
    ];

    for address in addresses {
        let page = web::page(address, None).expect("a web page");
        assert_eq!(page.url, "https://github.com/someone/thing", "{address}");
    }
    assert!(web::page("/a/local/folder", None).is_none());
    assert!(web::page("file://host.com/thing", None).is_none());
}
