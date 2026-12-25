use std::ffi::OsString;
use std::path::Path;

use super::Launch;
use crate::e2e::fixture::Repo;
use crate::open_windows::Wants;

fn repository(test: &str) -> Repo {
    let repo = Repo::empty(test);
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("src/lib.txt", "library\n");
    repo
}

fn wants(path: Option<&Path>, flags: &[&str]) -> Option<Wants> {
    let flags = flags.iter().map(OsString::from);
    let path = path.map(|path| path.as_os_str().to_os_string());
    Launch::from_args(path.into_iter().chain(flags)).wants()
}

#[test]
fn a_plain_path_wants_the_repository_root() {
    // TEST_POINT: a start from a folder inside an open repository must find that window.
    let repo = repository("wants-plain");
    let plain = Some(Wants {
        root: repo.path().to_path_buf(),
        shows_changes: false,
        select: None,
    });
    assert_eq!(wants(Some(repo.path()), &[]), plain);
    assert_eq!(wants(Some(&repo.path().join("src")), &[]), plain);
}

#[test]
fn the_changes_mode_wants_the_changes_and_the_named_file() {
    // TEST_POINT: Harness opens Git this way and the open window has to select the file.
    let repo = repository("wants-changes");
    let flags = ["--mode", "changes", "--select", "src/lib.txt"];
    assert_eq!(
        wants(Some(&repo.path().join("src")), &flags),
        Some(Wants {
            root: repo.path().to_path_buf(),
            shows_changes: true,
            select: Some("src/lib.txt".into()),
        })
    );
}

#[test]
fn a_start_that_asks_for_more_wants_no_open_window() {
    // TEST_POINT: an open window cannot do these, so handing the start over would lose them.
    let repo = repository("wants-more");
    for flags in [
        &["--mode", "files"][..],
        &["--mode", "history"],
        &["--mode", "repos"],
        &["--compare", "main", "other"],
        &["--popup", "picker"],
        &["--message", "text"],
    ] {
        assert_eq!(wants(Some(repo.path()), flags), None, "{flags:?}");
    }
}

#[test]
fn a_start_without_an_existing_path_wants_no_open_window() {
    // TEST_POINT: with no folder there is nothing to match against an open window.
    let repo = repository("wants-nowhere");
    assert_eq!(wants(None, &[]), None);
    assert_eq!(wants(Some(&repo.path().join("missing")), &[]), None);
}
