use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

struct TempDir(PathBuf);

impl TempDir {
    fn new(test: &str) -> TempDir {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir()
            .join("nobs-git-tabs-state-tests")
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

fn sample() -> SavedTabs {
    SavedTabs {
        mode: Some("changes".into()),
        tabs: vec![
            SavedTab {
                kind: SavedKind::Diff {
                    group: "staged".into(),
                    path: "a.txt".into(),
                },
                pinned: true,
                preview: false,
            },
            SavedTab {
                kind: SavedKind::File {
                    path: "b/c.rs".into(),
                },
                pinned: false,
                preview: true,
            },
        ],
        active: Some(1),
    }
}

#[test]
fn tabs_round_trip_per_repository() {
    // TEST_POINT: mode, tab order, pin, preview and active must survive a save and load, separately per repository.
    let dir = TempDir::new("round-trip");
    let (one, two) = (Path::new("/repo/one"), Path::new("/repo/two/"));
    save(dir.path(), one, &sample()).unwrap();
    let files = SavedTabs {
        mode: Some("files".into()),
        ..SavedTabs::default()
    };
    save(dir.path(), two, &files).unwrap();
    assert_eq!(load(dir.path(), one).unwrap().value, sample());
    let second = load(dir.path(), Path::new("/repo/two")).unwrap().value;
    assert_eq!(second.mode.as_deref(), Some("files"));
    assert_eq!(
        load(dir.path(), Path::new("/other")).unwrap().value,
        SavedTabs::default()
    );
}

#[test]
fn malformed_entries_are_skipped_and_the_rest_kept() {
    // TEST_POINT: one bad tab, unknown group or unknown mode must not discard the valid tabs around it.
    let text = "/r:\n  mode: sideways\n  active: 0\n  tabs:\n    - {kind: file, path: ok.txt}\n    - {kind: diff, group: nowhere, path: x}\n    - {kind: file}\n    - {kind: dir, path: d}\n    - oops\n    - {kind: diff, group: untracked, path: n.txt, pinned: true}\n";
    let table = parse(text).unwrap();
    let got = &table["/r"];
    assert_eq!(got.mode, None);
    assert_eq!(got.tabs.len(), 2);
    assert_eq!(
        got.tabs[0].kind,
        SavedKind::File {
            path: "ok.txt".into()
        }
    );
    assert!(got.tabs[1].pinned);
    assert_eq!(got.active, Some(0));
}

#[test]
fn the_default_value_removes_the_repository_entry() {
    // TEST_POINT: closing every tab must delete the entry rather than leave an empty record behind.
    let dir = TempDir::new("default-removes");
    let root = Path::new("/repo/x");
    save(dir.path(), root, &sample()).unwrap();
    save(dir.path(), Path::new("/repo/y"), &sample()).unwrap();
    save(dir.path(), root, &SavedTabs::default()).unwrap();
    let text = fs::read_to_string(dir.path().join(FILE_NAME)).unwrap();
    assert!(!text.contains("/repo/x") && text.contains("/repo/y"));
    assert_eq!(load(dir.path(), root).unwrap().value, SavedTabs::default());
}

#[test]
fn an_out_of_range_active_index_is_dropped() {
    // TEST_POINT: an active index past the surviving tabs would panic or select nothing; it must read as no active tab.
    let table = parse("/r:\n  active: 5\n  tabs:\n    - {kind: file, path: a}\n").unwrap();
    assert_eq!(table["/r"].active, None);
    assert_eq!(table["/r"].tabs.len(), 1);
}
