use super::page::{Copy, Page, kinds, marked};
use crate::link::change::Change;
use crate::link::threads::{ListEntry, Mark, Note};
use crate::list::words::name_dialog;

#[test]
fn rows_that_come_go_and_move_are_the_same_on_both_sides() {
    let mut page = Page::new(5);
    let mut copy = Copy::default();
    let steps: [fn(&mut Vec<ListEntry>); 6] = [
        |_| {},
        |list| list.rotate_right(1),
        |list| drop(list.remove(2)),
        |list| list.insert(2, marked(9, Mark::Held)),
        |list| {
            list.swap(0, 3);
            list[1] = marked(1, Mark::Failed);
        },
        Vec::clear,
    ];

    for step in steps {
        step(&mut page.list);
        assert!(copy.take(page.shown().expect("a batch for each step")));
        assert_eq!(copy.list(), page.list);
    }
}

#[test]
fn a_moved_row_is_not_sent_again() {
    let mut page = Page::begun(3);
    page.list.rotate_right(1);

    let batch = page.shown().expect("the new order");

    let keys = ["t:3", "t:1", "t:2"].map(str::to_string).to_vec();
    assert_eq!(batch.changes, [Change::ListOrder { keys }]);
}

#[test]
fn of_500_threads_only_the_one_that_changed_is_sent() {
    let mut page = Page::begun(500);
    page.list[249] = marked(250, Mark::Waiting);

    let batch = page.shown().expect("the changed row");

    let entry = marked(250, Mark::Waiting);
    assert_eq!(batch.changes, [Change::ListItem { entry }]);
}

#[test]
fn streamed_text_sends_nothing_of_the_list() {
    let mut page = Page::begun(40);
    page.say("One");
    page.shown().expect("the reply");

    for _ in 0..1000 {
        page.say(" more");
        let batch = page.shown().expect("the grown reply");
        assert_eq!(kinds(&batch), ["grew"]);
    }
}

#[test]
fn the_list_that_was_read_is_sent_whole_also_when_it_is_empty() {
    let mut page = Page::new(0);
    page.is_listed = false;
    page.shown().expect("the first batch");
    page.is_listed = true;

    let batch = page.shown().expect("the list");

    let (is_listed, items) = (true, Vec::new());
    assert_eq!(batch.changes, [Change::List { is_listed, items }]);
}

#[test]
fn a_note_and_a_dialog_come_and_go_once() {
    let mut page = Page::begun(1);
    page.note = Some(Note {
        text: "Opening".to_string(),
        is_failure: false,
        can_hide: false,
    });
    page.dialog = Some(name_dialog(1, "Thread 1", None));
    let batch = page.shown().expect("both");
    assert_eq!(kinds(&batch), ["note", "dialog"]);
    assert_eq!(page.shown(), None);

    (page.note, page.dialog) = (None, None);

    let batch = page.shown().expect("both gone");
    let (note, dialog) = (None, None);
    assert_eq!(
        batch.changes,
        [Change::Note { note }, Change::Dialog { dialog }]
    );
}
