use std::fs;
use std::time::{Duration, Instant};

use super::{COPY, bytes, filled, mark, names, start};
use crate::instance::{OPEN_ELSEWHERE, Start, Wants, hold, start as start_app};
use crate::store::tests::support::Scratch;
use crate::takeover::{MARK, ready};

const LONGEST: Duration = Duration::from_secs(20);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

#[test]
fn nothing_is_copied_or_opened_while_another_harness_holds_the_folder() {
    // TEST_POINT: R22, an old Harness that is open but hangs still owns the folder
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let first = hold(&data).expect("the lock");
    let before = bytes(&data);

    let refusal = start(&data).expect_err("no start");

    let text = refusal.text();
    assert!(
        text.contains("already open but does not answer. Nothing was changed."),
        "{text}"
    );
    assert_eq!(names(scratch.path()), ["harness"]);
    assert_eq!(bytes(&data), before);
    drop(first);
    start(&data).expect("a start once the other one is closed");
    let _second = hold(&data).expect("the lock");
    start(&data).expect("a marked folder opens without saving, as before");
}

#[test]
fn a_folder_with_nothing_in_it_needs_no_copy_when_it_is_held_elsewhere() {
    let scratch = Scratch::new();
    let data = scratch.file("harness");
    let _first = hold(&data).expect("the lock");

    ready(&data, &Err(OPEN_ELSEWHERE.to_string())).expect("a window that says why it is empty");

    assert!(!data.join(MARK).exists());

    let file = scratch.file("file");
    fs::write(&file, "x").expect("a file in the place of the folder");
    start(&file).expect("a window that says why it is empty");
}

#[test]
fn of_two_starts_at_once_one_copies_and_the_other_is_handed_over() {
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let (ends, ended) = flume::bounded(1);
    let starts = (0..2).map(|_| {
        let (data, ends, ended) = (data.clone(), ends.clone(), ended.clone());
        std::thread::spawn(move || match start_app(&data, &Wants::Front) {
            Start::First(mut held) => {
                let asked = held.requests().expect("a first one that listens");
                let hold = Ok(held);
                ready(&data, &hold).expect("a copy");
                let end = Instant::now() + LONGEST;
                while ended.is_empty() && Instant::now() < end {
                    if let Ok(asked) = asked.recv_timeout(LOOK_AGAIN) {
                        asked.done();
                    }
                }
                "first"
            }
            Start::Asked => {
                let _ = ends.try_send(());
                "asked"
            }
            Start::Alone(_) => "alone",
        })
    });
    let starts: Vec<_> = starts.collect();
    let mut kinds: Vec<_> = starts
        .into_iter()
        .map(|start| start.join().expect("a start"))
        .collect();
    kinds.sort_unstable();

    assert_ne!(kinds[0], kinds[1]);
    assert_eq!(names(scratch.path()), ["harness", COPY]);
    assert!(mark(&data).contains(COPY));
}

#[test]
fn a_folder_that_cannot_be_written_and_holds_threads_stops_the_start() {
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let note = "The folder of Harness cannot be written: no. Its threads are not shown.";

    let refusal = ready(&data, &Err(note.to_string())).expect_err("no start");

    let text = refusal.text();
    assert!(
        text.contains("the folder of Harness cannot be written. Nothing"),
        "{text}"
    );
    assert_eq!(fs::read_dir(scratch.path()).expect("the folder").count(), 1);
}
