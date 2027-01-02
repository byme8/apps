mod page;
mod rows;

use crate::link::change::Change;
use crate::link::outlet::Outlet;
use crate::link::threads::Mark;
use crate::thread::transcript::Transcript;
use page::{Copy, Page, kinds, marked, thread};

const WHOLE: [&str; 35] = [
    "appearance",
    "sidebar",
    "folders",
    "list",
    "titles",
    "note",
    "dialog",
    "finding",
    "reach",
    "apparatus",
    "board",
    "boardLanes",
    "boardHere",
    "boardGoing",
    "leading",
    "large",
    "sidePanel",
    "sidePanelText",
    "details",
    "run",
    "citations",
    "messageBox",
    "options",
    "commands",
    "foundFiles",
    "drag",
    "newTask",
    "limits",
    "terminal",
    "device",
    "head",
    "standing",
    "composed",
    "picture",
    "shape",
];

#[test]
fn the_first_batch_and_one_asked_for_again_are_whole() {
    let mut page = Page::new(3);
    let first = page.shown().expect("the first batch");
    assert_eq!((first.number, first.whole), (1, true));
    assert_eq!(kinds(&first), WHOLE);

    page.outlet.show_all_again();

    let again = page.shown().expect("all again");
    assert_eq!((again.number, again.whole), (2, true));
    assert_eq!(again.changes, first.changes);
    assert_eq!(page.shown(), None);
}

#[test]
fn numbers_have_no_gap_when_nothing_changed_between() {
    let mut page = Page::begun(3);
    assert_eq!(page.shown(), None);
    page.list[0] = marked(1, Mark::Working);
    assert_eq!(page.shown().map(|batch| batch.number), Some(2));
    assert_eq!(page.shown(), None);

    assert!(page.outlet.flush(7));

    let flush = page.batches.try_recv().expect("the flush");
    assert_eq!((flush.number, flush.whole), (3, false));
    assert_eq!(flush.changes, [Change::Flush { number: 7 }]);
    page.list[0] = marked(1, Mark::Finished);
    assert_eq!(page.shown().map(|batch| batch.number), Some(4));
}

#[test]
fn a_dropped_batch_is_a_gap_and_the_whole_after_it_mends_the_rows() {
    let mut page = Page::new(4);
    let mut copy = Copy::default();
    assert!(copy.take(page.shown().expect("the first batch")));

    page.list[1] = marked(2, Mark::Asking);
    page.shown().expect("the batch that is dropped");
    page.list.remove(3);
    assert!(!copy.take(page.shown().expect("the batch after it")));
    page.outlet.show_all_again();

    assert!(copy.take(page.shown().expect("a whole batch")));
    assert_eq!(copy.list(), page.list);
    page.list.insert(0, thread(9));
    assert!(copy.take(page.shown().expect("the next batch")));
    assert_eq!(copy.list(), page.list);
}

#[test]
fn a_switch_is_an_ordinary_batch_without_the_list() {
    let mut page = Page::begun(3);
    page.say("One");
    page.shown().expect("the reply");
    page.thread = 2;
    page.transcript = Transcript::default();

    let batch = page.shown().expect("the switch");

    assert_eq!((batch.number, batch.whole), (3, false));
    assert_eq!(kinds(&batch), WHOLE[30..]);
}

#[test]
fn a_switch_that_ends_a_mark_sends_the_row_before_the_picture() {
    let mut page = Page::new(3);
    page.list[1] = marked(2, Mark::Finished);
    page.shown().expect("the first batch");
    page.list[1] = thread(2);
    page.thread = 2;

    let batch = page.shown().expect("the switch");

    assert_eq!(kinds(&batch)[0], "listItem");
    assert_eq!(kinds(&batch)[1..], WHOLE[30..]);
}

#[test]
fn a_batch_that_did_not_arrive_is_followed_by_a_whole_one() {
    let (sender, batches) = flume::bounded(1);
    let mut page = Page::new(2);
    page.outlet = Outlet::new(Box::new(move |batch| sender.try_send(batch).is_ok()));
    assert!(page.show());
    page.list[0] = marked(1, Mark::Working);
    assert!(!page.show());
    batches.recv().expect("the first batch");

    assert!(page.show());

    let whole = batches.recv().expect("the whole batch");
    assert_eq!((whole.number, whole.whole), (3, true));
    assert_eq!(kinds(&whole), WHOLE);
}
