use super::*;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("nobs_start_test_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self) -> PathBuf {
        self.0.join("commands.json")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cmd(name: &str) -> Command {
    Command {
        name: name.into(),
        target: Target::Shell {
            line: format!("echo {name}"),
        },
    }
}

fn item(name: &str) -> Item {
    Item {
        name: name.into(),
        target: Target::Shell {
            line: String::new(),
        },
    }
}

// TEST_POINT: everything the store keeps survives save and load
#[test]
fn save_load_round_trips() {
    let temp = TempDir::new("round_trip");
    let mut store = Store::load_from(temp.file());
    store.put(None, cmd("a"));
    store.show_app_icons = true;
    store.record(&item("a"), "Al", 42);
    store.save().unwrap();

    let loaded = Store::load_from(temp.file());
    assert!(loaded.load_error().is_none());
    assert_eq!(loaded.commands.len(), 1);
    assert_eq!(loaded.commands[0].target, cmd("a").target);
    assert!(loaded.show_app_icons);
    assert_eq!(loaded.launches(&item("a")), 1);
    assert_eq!(loaded.last_used(&item("a")), 42);
    let runs = loaded.runs(&item("a"));
    assert_eq!((runs[0].query, runs[0].count, runs[0].last), ("al", 1, 42));
}

// TEST_POINT: first run has no file and must start empty without an error
#[test]
fn missing_file_loads_empty() {
    let temp = TempDir::new("missing");
    let store = Store::load_from(temp.file());
    assert!(store.load_error().is_none() && store.commands.is_empty());
    assert!(store.save().is_ok());
}

// TEST_POINT: an unreadable file sets the error and save must not overwrite the user's data
#[test]
fn corrupt_file_blocks_save() {
    for (tag, bytes) in [
        ("utf8", &[0xff, 0xfe, 0x00][..]),
        ("json", &b"{ not json"[..]),
    ] {
        let temp = TempDir::new(tag);
        std::fs::write(temp.file(), bytes).unwrap();
        let mut store = Store::load_from(temp.file());
        assert!(store.load_error().is_some(), "{tag}");
        store.put(None, cmd("x"));
        assert!(store.save().is_err(), "{tag}");
        assert_eq!(std::fs::read(temp.file()).unwrap(), bytes, "{tag}");
    }
}

// TEST_POINT: a file written before history, icons and last-used existed still loads
#[test]
fn old_file_without_new_fields_loads() {
    let temp = TempDir::new("old");
    let old = r#"{"commands":[{"name":"x","target":{"kind":"url","url":"https://a.b"}}],"launches":{"Url:x":3}}"#;
    std::fs::write(temp.file(), old).unwrap();
    let store = Store::load_from(temp.file());
    assert!(store.load_error().is_none());
    assert_eq!(store.commands.len(), 1);
    assert!(!store.show_app_icons);
    assert_eq!(store.last_used(&item("x")), 0);
    assert!(store.runs(&item("x")).is_empty());
}

// TEST_POINT: edit and delete address a command by name and target, not by a stale index
#[test]
fn edit_and_delete_by_key_after_delete() {
    let mut store = Store::default();
    for n in ["a", "b", "c"] {
        store.put(None, cmd(n));
    }
    assert!(store.remove(&cmd("a")).is_some());
    store.put(Some(&cmd("c")), cmd("c2"));
    let names: Vec<&str> = store.commands.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["b", "c2"]);
    assert!(store.remove(&cmd("b")).is_some());
    assert!(store.remove(&cmd("b")).is_none());
    assert_eq!(store.commands.len(), 1);
}

// TEST_POINT: history is capped and keeps the most recent entries
#[test]
fn history_cap_keeps_recent() {
    let mut store = Store::default();
    let it = item("a");
    for i in 0..(HISTORY_CAP as u64 + 100) {
        store.record(&it, &format!("q{i}"), i);
    }
    let runs = store.runs(&it);
    assert_eq!(runs.len(), HISTORY_CAP);
    assert!(runs.iter().any(|r| r.query == "q599"));
    assert!(!runs.iter().any(|r| r.query == "q0"));
    assert_eq!(store.launches(&it), HISTORY_CAP as u64 + 100);
}

// TEST_POINT: a status entry in commands.json deserializes into Target::Status
#[test]
fn status_entry_deserializes() {
    let json = r#"{"commands":[{"name":"x","target":{"kind":"status","line":"echo hi","display":"{a}"}}]}"#;
    let store: Store = serde_json::from_str(json).unwrap();
    match &store.commands[0].target {
        Target::Status { line, display } => {
            assert_eq!((line.as_str(), display.as_str()), ("echo hi", "{a}"));
        }
        other => panic!("not a status: {other:?}"),
    }
}

// TEST_POINT: a commands.json written before status lines existed still loads
#[test]
fn file_without_status_entries_loads() {
    let json = r#"{"commands":[{"name":"a","target":{"kind":"shell","line":"echo a"}},{"name":"b","target":{"kind":"url","url":"https://x.y"}}]}"#;
    let store: Store = serde_json::from_str(json).unwrap();
    assert_eq!(store.commands.len(), 2);
    assert!(matches!(store.commands[0].target, Target::Shell { .. }));
}
