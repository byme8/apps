use std::path::PathBuf;

use crate::server::command::Command;
use crate::server::openings::Openings;
use crate::thread::ThreadId;

const THREAD: ThreadId = ThreadId(4);

fn create() -> Command {
    Command::Create {
        thread: THREAD,
        harness: "fake".to_string(),
        folder: PathBuf::from("/work"),
        symbols: false,
    }
}

fn resume() -> Command {
    Command::Resume {
        thread: THREAD,
        harness: "fake".to_string(),
        folder: PathBuf::from("/work"),
        session: "s".to_string(),
        mark: None,
        sent: Vec::new(),
        fork: false,
        symbols: false,
    }
}

#[test]
fn the_answer_of_an_earlier_opening_of_a_thread_is_stale() {
    // TEST_POINT: stage 4, a late answer of an earlier opening must not change a thread that was reopened
    let mut openings = Openings::default();
    openings.sent(1, &create());
    openings.sent(5, &resume());

    assert!(openings.is_stale(1, &create()));
    assert!(!openings.is_stale(5, &resume()));
}

#[test]
fn an_answer_to_a_command_of_another_thread_is_never_stale() {
    // TEST_POINT: the check is per thread, so one thread's reopening does not silence another
    let mut openings = Openings::default();
    openings.sent(1, &create());
    let other = Command::Close {
        thread: ThreadId(9),
    };

    assert!(!openings.is_stale(2, &other));
    assert!(!openings.is_stale(2, &Command::Hello { version: 2 }));
}

#[test]
fn a_thread_that_is_closing_drops_its_updates_until_the_close_is_answered() {
    // TEST_POINT: updates that arrive after Close must not reach a thread that was closed
    let mut openings = Openings::default();
    let close = Command::Close { thread: THREAD };
    openings.sent(3, &close);

    assert!(openings.is_closing(THREAD));
    openings.answered(2, &close);
    assert!(openings.is_closing(THREAD));
    openings.answered(3, &close);
    assert!(!openings.is_closing(THREAD));
}
