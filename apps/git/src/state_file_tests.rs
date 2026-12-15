use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::set_aside_path;
use crate::{recent, recent_json, tree_state};

struct TempDir(PathBuf);

impl TempDir {
    fn new(test: &str) -> TempDir {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir()
            .join("nobs-git-state-tests")
            .join(format!("{}-{test}-{nanos}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn corrupt_recent_file_is_set_aside_not_overwritten() {
    // TEST_POINT: a recent list that fails to parse used to read as empty and the next save wiped it.
    let dir = TempDir::new("recent-corrupt");
    let file = dir.path().join(recent::FILE_NAME);
    let garbage = "[{\"path\": \"C:/a\", \"opened\": 1}, oops";
    fs::write(&file, garbage).unwrap();

    let recorded = recent::record(dir.path(), Path::new("C:/b"), 7).unwrap();

    assert!(recorded.note.unwrap().contains("recent.json.bad"));
    assert_eq!(recorded.value.len(), 1);
    assert_eq!(fs::read_to_string(set_aside_path(&file)).unwrap(), garbage);
    let again = recent::load(dir.path()).unwrap();
    assert!(again.note.is_none());
    assert_eq!(again.value, recorded.value);
}

#[test]
fn corrupt_tree_file_is_set_aside_not_overwritten() {
    // TEST_POINT: a tree state that fails to parse used to read as empty and the next save wiped it.
    let dir = TempDir::new("tree-corrupt");
    let file = dir.path().join(tree_state::FILE_NAME);
    let garbage = "- just\n- a list\n";
    fs::write(&file, garbage).unwrap();
    let keys: HashSet<String> = ["refs/heads/feature".to_string()].into();

    let note = tree_state::save(dir.path(), Path::new("C:/repo"), &keys).unwrap();

    assert!(note.unwrap().contains("tree.yaml.bad"));
    assert_eq!(fs::read_to_string(set_aside_path(&file)).unwrap(), garbage);
    let loaded = tree_state::load(dir.path(), Path::new("C:/repo")).unwrap();
    assert!(loaded.note.is_none());
    assert_eq!(loaded.value, keys);
}

#[test]
fn recent_reader_ignores_unknown_keys() {
    // TEST_POINT: a newer build may add fields; an older one must still read the list.
    let text = r#"[
      {"pinned": true, "path": "C:/a", "meta": {"tags": ["x", -2.5e3, null, {}]}, "opened": 5},
      {"path": "C:/b", "opened": 3, "extra": "\"quoted\""}
    ]"#;
    let list = recent_json::parse(text).unwrap();
    let paths: Vec<_> = list.iter().map(|r| (r.path.clone(), r.opened)).collect();
    assert_eq!(
        paths,
        vec![(PathBuf::from("C:/a"), 5), (PathBuf::from("C:/b"), 3)]
    );
}

#[test]
fn tree_reader_ignores_unknown_keys() {
    // TEST_POINT: entries that are not a repository's folder list are skipped, not fatal.
    let text = "version: 2\nsettings:\n  wide: true\nc:\\repo:\n- refs/heads/a\n- 7\n";
    let table = tree_state::parse(text).unwrap();
    assert_eq!(table.len(), 1);
    assert_eq!(table["c:\\repo"], vec!["refs/heads/a".to_string()]);
}
