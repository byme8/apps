use std::collections::BTreeMap;

use super::key_check::{effective, issues, normal, overridden, parse_sequence};
use super::key_table::{KeyEntry, table};
use crate::keymap_file::KeymapFile;

pub(super) fn entry(title: &str) -> &'static KeyEntry {
    table().iter().find(|e| e.title == title).unwrap()
}

pub(super) fn file(entries: &[(&str, &[&str])]) -> KeymapFile {
    let bindings: BTreeMap<String, Vec<String>> = entries
        .iter()
        .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
        .collect();
    KeymapFile { bindings }
}

#[test]
fn valid_keys_and_sequences_parse() {
    // TEST_POINT: single strokes and space-separated chords are both accepted.
    assert_eq!(parse_sequence("ctrl-k").unwrap().len(), 1);
    assert_eq!(parse_sequence("ctrl-k ctrl-c").unwrap().len(), 2);
    assert_eq!(normal("shift-ctrl-a"), normal("ctrl-shift-a"));
}

#[test]
fn bad_key_strings_are_rejected_and_the_message_quotes_the_key() {
    // TEST_POINT: the user must see which string gpui could not understand.
    let err = parse_sequence("ctrl-").unwrap_err();
    assert!(err.contains("ctrl-"), "{err}");
    assert!(parse_sequence("   ").unwrap_err().contains("no keys"));
    assert!(normal("ctrl-").is_none());
}

#[test]
fn issues_name_the_entry_for_unknown_actions_and_bad_keys() {
    // TEST_POINT: every error line starts with the action so the user can find the line in the file.
    let bad = file(&[
        (entry("Refresh").action, &["f5", "ctrl-"]),
        ("agit::Nope", &["a"]),
    ]);
    let found = issues(&bad);
    assert_eq!(found.len(), 2);
    let unknown = found.iter().find(|i| i.action == "agit::Nope").unwrap();
    assert_eq!(unknown.text(), "agit::Nope: unknown action");
    let key = found
        .iter()
        .find(|i| i.action == entry("Refresh").action)
        .unwrap();
    assert!(key.text().starts_with(&format!("{}: ", key.action)) && key.text().contains("ctrl-"));
}

#[test]
fn empty_list_is_valid_and_removes_every_key() {
    // TEST_POINT: `[]` is the documented way to unbind an action.
    let none = file(&[(entry("Refresh").action, &[])]);
    assert!(issues(&none).is_empty());
    assert!(effective(entry("Refresh"), &none).is_empty());
    assert!(overridden(entry("Refresh"), &none));
}

#[test]
fn effective_falls_back_to_defaults_when_any_key_is_invalid() {
    // TEST_POINT: a half-broken override must not leave the action unbound or half-bound.
    let broken = file(&[(entry("Refresh").action, &["ctrl-j", "ctrl-"])]);
    assert_eq!(effective(entry("Refresh"), &broken), vec!["f5".to_string()]);
    assert!(!overridden(entry("Refresh"), &broken));
    let fine = file(&[(entry("Refresh").action, &["ctrl-j"])]);
    assert_eq!(
        effective(entry("Refresh"), &fine),
        vec!["ctrl-j".to_string()]
    );
    assert!(overridden(entry("Refresh"), &fine));
}
