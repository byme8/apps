use super::Changes;

#[test]
fn the_lowest_key_that_changed_after_a_revision_is_known() {
    let mut changes = Changes::default();
    let keys = [1, 2, 3, 4, 2, 5, 6, 6, 4, 7];
    assert_eq!(changes.since(0), None);
    for key in keys {
        changes.note(key);
    }
    for seen in 0..=keys.len() {
        let lowest = keys[seen..].iter().min().copied();
        assert_eq!(changes.since(seen as u64), lowest, "after {seen}");
    }
}

#[test]
fn a_text_that_grows_leaves_no_trail() {
    let mut changes = Changes::default();
    changes.note(1);
    for _ in 0..1000 {
        changes.note(2);
    }
    assert_eq!(changes.lowest.len(), 2);
}

#[test]
fn a_revision_of_something_newer_means_that_all_changed() {
    assert_eq!(Changes::default().since(3), Some(0));
}
