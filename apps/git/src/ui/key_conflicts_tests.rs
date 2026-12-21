use super::key_check_tests::{entry, file};
use super::key_conflicts::{clashes, git_user};
use crate::keymap_file::KeymapFile;

#[test]
fn default_bindings_have_no_clash() {
    // TEST_POINT: shipping defaults must not warn; AGit "down" and AGitSearch "down" are in different contexts.
    let found = clashes(&KeymapFile::default());
    assert!(
        found.is_empty(),
        "{:?}",
        found.iter().map(|c| &c.keys).collect::<Vec<_>>()
    );
}

#[test]
fn same_context_with_shared_keys_clashes() {
    // TEST_POINT: two actions in AGit sharing one key is the warning check-keys prints.
    let f = file(&[(entry("Move Down").action, &["up"])]);
    let found = clashes(&f);
    assert!(found.iter().any(|c| c.keys == "up"
        && [c.first.title, c.second.title].contains(&"Move Down")
        && [c.first.title, c.second.title].contains(&"Move Up")));
}

#[test]
fn agit_and_agit_search_do_not_overlap() {
    // TEST_POINT: a key bound in the search box context and in the list context is not a clash.
    let f = file(&[(entry("Search to List").action, &["up"])]);
    assert!(clashes(&f).is_empty());
    assert!(git_user(entry("Search to List"), "up", &f).is_none());
}

#[test]
fn contextless_binding_overlaps_every_context() {
    // TEST_POINT: a binding with no context is live everywhere, so it clashes with AGit and AGitSearch entries.
    let f = file(&[(entry("Refresh").action, &["up"])]);
    let found = clashes(&f);
    assert!(
        found
            .iter()
            .any(|c| c.keys == "up" && [c.first.title, c.second.title].contains(&"Refresh"))
    );
    let f = file(&[(entry("Refresh").action, &["down"])]);
    let titles: Vec<&str> = clashes(&f)
        .iter()
        .flat_map(|c| [c.first.title, c.second.title])
        .collect();
    assert!(titles.contains(&"Search to List") && titles.contains(&"Move Down"));
}

#[test]
fn git_user_names_the_other_owner_of_a_key() {
    // TEST_POINT: the key editor warns with the action that already uses the typed keys.
    let f = KeymapFile::default();
    let owner = git_user(entry("Move Down"), "up", &f).unwrap();
    assert_eq!(owner.title, "Move Up");
    assert!(git_user(entry("Move Down"), "ctrl-alt-shift-q", &f).is_none());
    assert!(git_user(entry("Move Down"), "ctrl-", &f).is_none());
}
