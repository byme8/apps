use std::collections::BTreeMap;

use rust_database::Entity;

use crate::store::conversation::{Collections, every_collection};

const RECORD: &str = include_str!("layouts.txt");

struct Stored {
    name: &'static str,
    version: u32,
    layout: String,
    unread: Vec<u32>,
}

impl Collections for Vec<Stored> {
    fn with<T: Entity>(mut self) -> Self {
        let (codec, layout) = T::codec_id().split_once('#').expect("a layout");
        let (_, version) = codec.rsplit_once(":v").expect("a version");
        let version = version.parse().expect("a number");
        self.push(Stored {
            name: T::NAME,
            version,
            layout: layout.to_string(),
            unread: (1..version).filter(|old| !reads::<T>(*old)).collect(),
        });
        self
    }
}

fn reads<T: Entity>(version: u32) -> bool {
    let Err(refused) = T::decode(&version.to_le_bytes()) else {
        return true;
    };
    let refused = refused.to_string();
    !["unknown version", "cannot read record version"]
        .iter()
        .any(|unknown| refused.contains(unknown))
}

fn recorded(record: &str) -> BTreeMap<(&str, u32), &str> {
    let mut found = BTreeMap::new();
    for line in record.lines() {
        let parts: Vec<_> = line.split(' ').collect();
        let [name, version, layout] = parts[..] else {
            panic!("layouts.txt: {line:?} is not `name vN layout`");
        };
        let version = version.strip_prefix('v').and_then(|v| v.parse().ok());
        let version = version.expect("a version in layouts.txt");
        let twice = found.insert((name, version), layout);
        assert_eq!(twice, None, "layouts.txt has {name} v{version} twice");
    }
    found
}

fn fault(stored: &Stored, record: &str) -> Option<String> {
    let Stored {
        name,
        version,
        layout,
        unread,
    } = stored;
    let record = recorded(record);
    if let Some(old) = unread.first() {
        return Some(format!("{name}: v{version} has no reader for v{old}"));
    }
    match record.get(&(*name, *version)) {
        Some(kept) if kept == layout => None,
        Some(_) => Some(format!(
            "{name}: its fields changed, but v{version} is already in people's databases. \
             Raise its version and keep a reader for v{version}. Never edit its line in layouts.txt."
        )),
        None => Some(format!(
            "{name}: v{version} is new. Add this line to layouts.txt: {name} v{version} {layout}"
        )),
    }
}

#[test]
fn a_stored_layout_never_changes_without_a_new_version() {
    // TEST_POINT: a changed layout under an old version closes the whole database of everyone who has one
    let stored = every_collection(Vec::new());
    let faults: Vec<_> = stored.iter().filter_map(|one| fault(one, RECORD)).collect();
    assert!(faults.is_empty(), "\n{}", faults.join("\n"));
}

#[test]
fn a_changed_layout_a_new_version_and_a_missing_reader_are_each_told() {
    // TEST_POINT: the check itself must see the change that closed a real database
    let stored = |version, layout: &str, unread| Stored {
        name: "entries",
        version,
        layout: layout.to_string(),
        unread,
    };
    let told = |stored: Stored| fault(&stored, "entries v6 aaaa");

    assert_eq!(told(stored(6, "aaaa", vec![])), None);
    let changed = told(stored(6, "bbbb", vec![])).expect("a fault");
    assert!(changed.contains("Raise its version"), "{changed}");
    let new = told(stored(7, "bbbb", vec![])).expect("a fault");
    assert!(new.ends_with("entries v7 bbbb"), "{new}");
    let unread = told(stored(7, "bbbb", vec![6])).expect("a fault");
    assert!(unread.contains("no reader for v6"), "{unread}");
}
