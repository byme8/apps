use std::env;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{COPY, bytes, count_of, filled, names, start};
use crate::process;
use crate::store::Store;
use crate::store::tests::published::last;
use crate::store::tests::support::Scratch;
use crate::takeover::system::END_AT;

const DATA: &str = "HARNESS_TEST_TAKEOVER";
const CHILD: &str = "takeover::tests::crashes::a_start_that_ends_where_it_is_told";
const LONGEST: Duration = Duration::from_secs(60);

fn whole_start(data: &Path) {
    start(data).expect("a start");
    let mut store = Store::open(data.to_path_buf(), None);
    assert!(store.wait_for_list(LONGEST));
    assert!(store.is_saving(), "{:?}", store.notices());
}

#[test]
#[ignore = "run by the other tests of this file, in a process of its own"]
fn a_start_that_ends_where_it_is_told() {
    let data = env::var_os(DATA).expect("a folder of the test");
    whole_start(&PathBuf::from(data));
}

fn start_killed_at(data: &Path, point: &str) {
    let output = process::program(&env::current_exe().expect("the test program"))
        .args(["--exact", CHILD, "--ignored"])
        .env(DATA, data)
        .env(END_AT, point)
        .output()
        .expect("a start in a process of its own");
    let said = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.signal(),
        Some(libc::SIGKILL),
        "{point}: {said}"
    );
}

#[test]
fn a_start_killed_anywhere_in_the_copy_is_made_good_by_the_next() {
    // TEST_POINT: R22, `kill -9` leaves the threads and one whole copy, never a part of one
    for point in ["file", "compared", "renamed", "copied", "marked"] {
        let scratch = Scratch::new();
        let data = filled(&scratch);
        let (before, count) = (bytes(&data), count_of(&data));

        start_killed_at(&data, point);
        assert_eq!(bytes(&data), before, "{point}");
        whole_start(&data);

        assert_eq!(names(scratch.path()), ["harness", COPY], "{point}");
        assert_eq!(bytes(&scratch.file(COPY)), before, "{point}");
        assert_eq!(count_of(&data), count, "{point}");
    }
}

#[test]
fn a_start_killed_in_the_migration_keeps_the_first_copy_and_every_thread() {
    // TEST_POINT: R22, the step that has no way back may end halfway
    const MORE_THAN_ONE_STEP: u64 = 1_005;
    let scratch = Scratch::new();
    let data = filled(&scratch);
    last::grow(&data, MORE_THAN_ONE_STEP);
    let (before, count) = (bytes(&data), count_of(&data));

    start_killed_at(&data, "migrating");
    whole_start(&data);

    assert_eq!(bytes(&scratch.file(COPY)), before);
    assert_eq!(count_of(&data), count);
}

#[test]
fn the_old_build_used_between_the_copy_and_the_migration_gets_a_second_copy() {
    // TEST_POINT: R22, a mark alone does not say that the threads of today are in the copy
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let first = bytes(&data);
    start_killed_at(&data, "marked");
    last::grow(&data, 1);
    let second = bytes(&data);

    whole_start(&data);

    let again = format!("{COPY}-2");
    assert_eq!(names(scratch.path()), ["harness", COPY, &again]);
    assert_eq!(bytes(&scratch.file(COPY)), first);
    assert_eq!(bytes(&scratch.file(&again)), second);
}
