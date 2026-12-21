use std::collections::BTreeMap;

use crate::keymap_file::{self, KeymapFile, Known};

const KNOWN: [Known; 2] = [
    Known {
        action: "agit::Up",
        title: "Move Up",
        group: "Lists",
        defaults: &["up"],
    },
    Known {
        action: "agit::Refresh",
        title: "Refresh",
        group: "Tools",
        defaults: &["f5", "ctrl-r"],
    },
];

fn file(entries: &[(&str, &[&str])]) -> KeymapFile {
    let bindings: BTreeMap<String, Vec<String>> = entries
        .iter()
        .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
        .collect();
    KeymapFile { bindings }
}

#[test]
fn render_then_parse_keeps_overrides_and_unknown_entries() {
    // TEST_POINT: saving the file must not drop an entry this build does not know (a newer or older version's action).
    let original = file(&[
        ("agit::Up", &["k"]),
        ("agit::FromTheFuture", &["ctrl-x", "alt-y"]),
    ]);
    let text = keymap_file::render(&original, &KNOWN);
    assert_eq!(keymap_file::parse(&text).unwrap(), original);
    assert!(text.contains("agit::FromTheFuture"));
}

#[test]
fn render_comments_out_actions_left_at_their_defaults() {
    // TEST_POINT: an action the user never changed stays a commented default so the file reads as a template.
    let text = keymap_file::render(&file(&[("agit::Up", &["k"])]), &KNOWN);
    assert!(text.contains("\n  agit::Up: [\"k\"]"));
    assert!(text.contains("\n  # agit::Refresh: [\"f5\", \"ctrl-r\"]"));
    assert_eq!(
        keymap_file::default_text(&KNOWN),
        keymap_file::render(&KeymapFile::default(), &KNOWN)
    );
    assert!(
        keymap_file::parse(&keymap_file::default_text(&KNOWN))
            .unwrap()
            .bindings
            .is_empty()
    );
}

#[test]
fn empty_list_means_no_keys() {
    // TEST_POINT: `[]` removes every key of an action and must survive a render and parse round trip.
    let parsed = keymap_file::parse("bindings:\n  agit::Up: []\n").unwrap();
    assert_eq!(parsed.bindings.get("agit::Up"), Some(&Vec::new()));
    let again = keymap_file::parse(&keymap_file::render(&parsed, &KNOWN)).unwrap();
    assert_eq!(again, parsed);
}

#[test]
fn blank_and_bindingless_files_parse_as_defaults() {
    // TEST_POINT: an empty file or one with only comments is a valid "all defaults" file, not an error.
    assert!(keymap_file::parse("").unwrap().bindings.is_empty());
    assert!(keymap_file::parse("  \n").unwrap().bindings.is_empty());
    assert!(
        keymap_file::parse("# only a comment\nbindings:\n")
            .unwrap()
            .bindings
            .is_empty()
    );
}

#[test]
fn broken_yaml_and_unknown_top_level_keys_are_errors() {
    // TEST_POINT: a typo such as `binding:` must be reported, not silently ignored.
    assert!(keymap_file::parse("bindings: [").is_err());
    assert!(keymap_file::parse("binding:\n  agit::Up: [\"k\"]\n").is_err());
    assert!(keymap_file::parse("bindings:\n  agit::Up: \"k\"\n").is_err());
}

#[test]
fn load_of_a_missing_file_is_the_default() {
    // TEST_POINT: first run has no keymap file yet and must read as defaults.
    let dir = std::env::temp_dir().join(format!("agit_keymap_missing_{}", std::process::id()));
    assert_eq!(
        keymap_file::load(&dir.join("keymap.yaml")).unwrap(),
        KeymapFile::default()
    );
}

#[test]
fn ensure_default_writes_once_and_never_overwrites() {
    // TEST_POINT: ensure_default must not clobber a file the user has edited.
    let dir = std::env::temp_dir().join(format!("agit_keymap_ensure_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("keymap.yaml");
    keymap_file::ensure_default(&path, &KNOWN).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        keymap_file::default_text(&KNOWN)
    );
    std::fs::write(&path, "bindings:\n  agit::Up: [\"k\"]\n").unwrap();
    keymap_file::ensure_default(&path, &KNOWN).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("[\"k\"]"));
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}
