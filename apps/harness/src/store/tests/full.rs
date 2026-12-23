use std::env;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use gpui::TestAppContext;

use super::support::{Scratch, flush, open};
use crate::process;
use crate::store::conversation::FILE;
use crate::store::list_in;

const CHILD: &str = "HARNESS_TEST_FULL_DISK";
const NAME: &str = "store::tests::full::a_write_that_fails_says_so_and_is_done_once_it_can_be";
const LONGEST: Duration = Duration::from_secs(40);
const LARGE: usize = 16 * 1024 * 1024;

fn limit_files(most: libc::rlim_t) {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: both calls get a pointer to a live `rlimit`, and ignoring SIGXFSZ only turns the
    // signal into an error of the write. The test runs this in a process of its own.
    let is_done = unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit) == 0 && {
            limit.rlim_cur = most.min(limit.rlim_max);
            libc::setrlimit(libc::RLIMIT_FSIZE, &limit) == 0
        }
    };
    assert!(is_done, "{}", io::Error::last_os_error());
}

fn write_to_a_full_disk(cx: &mut TestAppContext) {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let id = cx.update(|cx| {
        let id = store.new_thread(cx, "claude", Path::new("/work"));
        store.edit(cx, id, |record| record.started = true);
        id
    });
    flush(&store);
    let length = std::fs::metadata(scratch.file(FILE))
        .expect("the database")
        .len();
    let troubles = store.troubles();
    let large = "y".repeat(LARGE);

    limit_files(length);
    cx.update(|cx| store.edit(cx, id, |record| record.unsent.text.clone_from(&large)));
    let started = Instant::now();
    while store.failure().is_none() {
        assert!(started.elapsed() < LONGEST, "no failed write");
        let _ = troubles.recv_timeout(LONGEST);
    }
    let said = store.failure().expect("a note");
    let is_saving = store.is_saving();
    limit_files(libc::RLIM_INFINITY);

    assert!(said.starts_with("Changes are not saved: "), "{said}");
    assert!(!is_saving);
    assert!(store.conversations().flush(LONGEST));
    assert_eq!(store.failure(), None);
    drop(store);
    let saved = list_in(scratch.path());
    assert!(saved.threads[0].unsent.text == large, "the text is lost");
}

#[gpui::test]
fn a_write_that_fails_says_so_and_is_done_once_it_can_be(cx: &mut TestAppContext) {
    // TEST_POINT: R18, a full disk is told and loses nothing once there is room again
    if env::var_os(CHILD).is_some() {
        write_to_a_full_disk(cx);
        return;
    }
    let own = env::current_exe().expect("the test program");
    let output = process::program(&own)
        .args(["--exact", NAME, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("the test in a process of its own");

    let said = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}\n{errors}");
    assert!(said.contains("1 passed"), "{said}");
}
