use super::*;
use crate::ui::changes::Group;

fn file(name: &str) -> TabKey {
    TabKey::File(name.into())
}

fn tab(name: &str, preview: bool) -> EditorTab {
    EditorTab::new(file(name), preview)
}

fn names(tabs: &Tabs) -> Vec<String> {
    tabs.list.iter().map(|t| t.key.path().to_string()).collect()
}

fn kept(names: &[&str]) -> Tabs {
    let mut tabs = Tabs::default();
    for n in names {
        tabs.open(tab(n, false), |_| true);
    }
    tabs
}

fn active_name(tabs: &Tabs) -> Option<String> {
    tabs.active_key().map(|k| k.path().to_string())
}

#[test]
fn a_preview_replaces_the_clean_preview_and_never_duplicates() {
    // TEST_POINT: a single-click preview must reuse the one preview slot, and re-opening a key must not add a second tab.
    let mut tabs = Tabs::default();
    tabs.open(tab("a", true), |_| true);
    tabs.open(tab("b", true), |_| true);
    assert_eq!(names(&tabs), ["b"]);
    tabs.open(tab("b", false), |_| true);
    assert_eq!(names(&tabs), ["b"]);
    assert!(!tabs.list[0].preview);
    tabs.open(tab("c", true), |_| true);
    assert_eq!(names(&tabs), ["b", "c"]);
    tabs.open(tab("d", false), |_| true);
    tabs.open(tab("d", false), |_| true);
    assert_eq!(tabs.list.len(), 3);
    let mut dirty = Tabs::default();
    dirty.open(tab("a", true), |_| true);
    dirty.open(tab("b", true), |_| false);
    assert_eq!(names(&dirty), ["a", "b"]);
    assert!(
        !dirty.list[0].preview,
        "a dirty preview is kept, not replaced"
    );
}

#[test]
fn pinning_moves_to_the_pinned_group_end_and_bulk_close_skips_pinned() {
    // TEST_POINT: pinned tabs form a leading group, and Close Others/Right/All must never offer them.
    let mut tabs = kept(&["a", "b", "c", "d"]);
    tabs.set_pinned(2, true);
    tabs.set_pinned(3, true);
    assert_eq!(names(&tabs), ["c", "d", "a", "b"]);
    assert_eq!(tabs.pinned_count(), 2);
    assert_eq!(tabs.others(2), [file("b")]);
    assert_eq!(tabs.others(0), [file("a"), file("b")]);
    assert_eq!(tabs.right_of(2), [file("b")]);
    assert_eq!(tabs.right_of(0), [file("a"), file("b")]);
    assert_eq!(tabs.all(), [file("a"), file("b")]);
    tabs.set_pinned(0, false);
    assert_eq!(names(&tabs), ["d", "c", "a", "b"]);
}

#[test]
fn moving_stays_in_its_group_and_keeps_the_active_tab() {
    // TEST_POINT: dragging across the pinned boundary must clamp, and reordering must not change which tab is active.
    let mut tabs = kept(&["a", "b", "c", "d"]);
    tabs.set_pinned(0, true);
    tabs.set_pinned(1, true);
    assert_eq!(names(&tabs), ["a", "b", "c", "d"]);
    tabs.activate(3);
    assert!(tabs.move_tab(3, 0));
    assert_eq!(names(&tabs), ["a", "b", "d", "c"]);
    assert_eq!(active_name(&tabs).as_deref(), Some("d"));
    assert!(tabs.move_tab(0, 5));
    assert_eq!(names(&tabs), ["b", "a", "d", "c"]);
    assert!(!tabs.move_tab(0, 0));
    assert!(tabs.move_tab(2, 3));
    assert_eq!(names(&tabs), ["b", "a", "c", "d"]);
    assert_eq!(active_name(&tabs).as_deref(), Some("d"));
}

#[test]
fn restored_tabs_come_first_and_the_open_active_stays_active() {
    // TEST_POINT: tabs restored late must not displace what the user already opened or steal the active tab.
    let mut open = kept(&["x", "b"]);
    open.activate(0);
    let mut saved = Tabs::default();
    for n in ["a", "b", "c"] {
        saved.list.push(tab(n, false));
    }
    saved.active = Some(2);
    open.merge_restored(saved);
    assert_eq!(names(&open), ["a", "b", "c", "x"]);
    assert_eq!(active_name(&open).as_deref(), Some("x"));
    let mut empty = Tabs::default();
    let mut saved = Tabs::default();
    saved.list.push(tab("a", false));
    saved.list.push(tab("b", false));
    saved.active = Some(1);
    empty.merge_restored(saved);
    assert_eq!(active_name(&empty).as_deref(), Some("b"));
}

#[test]
fn rekey_merges_a_clean_tab_and_never_drops_a_dirty_one() {
    // TEST_POINT: renaming a tab onto an open key may merge only when nothing unsaved would be lost.
    let mut tabs = kept(&["a", "b"]);
    tabs.activate(0);
    tabs.rekey(0, file("b"), |_| false);
    assert_eq!(names(&tabs), ["b"]);
    assert_eq!(active_name(&tabs).as_deref(), Some("b"));

    let mut tabs = kept(&["a", "b"]);
    tabs.rekey(0, file("b"), |t| t.key == file("a"));
    assert_eq!(names(&tabs), ["b"]);
    let mut tabs = kept(&["a", "b"]);
    tabs.rekey(0, file("b"), |_| true);
    assert_eq!(names(&tabs), ["a", "b"], "both dirty: nothing is dropped");
    let mut tabs = kept(&["a", "b"]);
    let moved = TabKey::Diff(RowKey {
        group: Group::Changes,
        path: "z".into(),
    });
    tabs.rekey(0, moved, |_| false);
    assert_eq!(names(&tabs), ["z", "b"]);
}
