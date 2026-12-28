use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::time::Duration;

use super::{COPY, bytes, count_of, filled, mark, names, start};
use crate::store::Store;
use crate::store::tests::counting::count;
use crate::store::tests::published::last;
use crate::store::tests::support::{Scratch, open};
use crate::takeover::{LOOK, MARK, Refusal, folder, has_older_threads};

const LONGEST: Duration = Duration::from_secs(20);

#[test]
fn everything_is_copied_once_and_a_second_start_makes_no_other() {
    // TEST_POINT: R22, one copy before the first write, with pictures, links and empty folders
    let scratch = Scratch::new();
    let data = filled(&scratch);
    fs::create_dir(data.join("empty")).expect("an empty folder");
    symlink("images/3-1.png", data.join("link")).expect("a link");
    symlink("/no/such/file", data.join("broken")).expect("a broken link");
    fs::set_permissions(
        data.join("images/3-2.png"),
        fs::Permissions::from_mode(0o400),
    )
    .expect("a file that is only read");
    fs::create_dir(data.join("server")).expect("the unpacked server");
    fs::write(data.join("server/a.mjs"), "x").expect("the server");
    let before = bytes(&data);

    start(&data).expect("a start");

    let copy = scratch.file(COPY);
    assert_eq!(bytes(&copy), before);
    assert_eq!(folder::items(&copy).ok(), folder::items(&data).ok());
    let mode = |path: &str| {
        let about = fs::symlink_metadata(copy.join(path)).expect("a copied file");
        about.permissions().mode() & 0o777
    };
    assert_eq!((mode(""), mode("images/3-2.png")), (0o700, 0o400));
    assert!(!copy.join("server").exists() && !copy.join("threads.lock").exists());
    assert_eq!(mark(&data), format!(r#"{{"copy":"{COPY}"}}"#));
    assert_eq!(names(scratch.path()), ["harness", COPY]);

    let mut store = Store::open(data.clone(), None);
    assert!(store.wait_for_list(LONGEST));
    drop(store);
    fs::write(data.join("images/3-9.png"), "later").expect("a later picture");
    start(&data).expect("a second start");
    assert_eq!(names(scratch.path()), ["harness", COPY]);
    assert_eq!(bytes(&copy), before);
}

#[test]
fn a_new_user_gets_a_mark_and_no_copy() {
    let scratch = Scratch::new();
    let data = scratch.file("harness");

    start(&data).expect("a start");

    assert_eq!(names(scratch.path()), ["harness"]);
    assert_eq!(names(&data), [MARK, "threads.lock"]);
    assert_eq!(mark(&data), r#"{"copy":null}"#);
}

#[test]
fn threads_of_before_the_database_are_copied_too() {
    // TEST_POINT: the new build deletes `threads.json`, so a folder that has only it counts
    let scratch = Scratch::new();
    let data = scratch.file("harness");
    fs::create_dir(&data).expect("a data folder");
    fs::write(data.join("threads.json"), "[]").expect("an old list");

    start(&data).expect("a start");
    drop(open(&scratch));

    assert_eq!(names(&scratch.file(COPY)), ["threads.json"]);
}

#[test]
fn an_unfinished_copy_is_removed_and_a_whole_one_of_the_same_is_kept() {
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let unfinished = scratch.file("harness-before-web.partial");
    fs::create_dir(&unfinished).expect("an unfinished copy");
    fs::write(unfinished.join("harness.db"), "half").expect("half of it");
    start(&data).expect("a start");
    assert!(!unfinished.exists());

    fs::remove_file(data.join(MARK)).expect("as if it ended before the mark");
    fs::write(data.join("before-web.json.77.tmp"), "{").expect("half of a mark");
    start(&data).expect("a start");

    assert_eq!(names(scratch.path()), ["harness", COPY]);
}

#[test]
fn a_copy_of_another_state_stays_and_the_newest_one_is_found_again() {
    // TEST_POINT: R22, a name that is taken is never written over, not even an empty folder
    let scratch = Scratch::new();
    let data = filled(&scratch);
    fs::create_dir(scratch.file(COPY)).expect("an empty folder");
    let second = format!("{COPY}-2");
    fs::create_dir(scratch.file(&second)).expect("another state");
    fs::create_dir(scratch.file(&second).join("images")).expect("another state");
    fs::write(scratch.file(&second).join("harness.db"), "other").expect("another state");

    start(&data).expect("a start");
    fs::remove_file(data.join(MARK)).expect("as if it ended before the mark");
    start(&data).expect("a start");

    let third = format!("{COPY}-3");
    let all = ["harness", COPY, &second, &third];
    assert_eq!(names(scratch.path()), all);
    assert_eq!(names(&scratch.file(COPY)), Vec::<String>::new());
    let kept = fs::read_to_string(scratch.file(&second).join("harness.db"));
    assert_eq!(kept.ok().as_deref(), Some("other"));
    assert_eq!(bytes(&scratch.file(&third)).len(), 4);
    assert_eq!(mark(&data), format!(r#"{{"copy":"{third}"}}"#));
}

#[test]
fn a_picture_that_differs_only_inside_makes_the_copy_another_one() {
    let scratch = Scratch::new();
    let data = filled(&scratch);
    start(&data).expect("a start");
    fs::remove_file(data.join(MARK)).expect("as if it ended before the mark");
    let picture = data.join("images/3-1.png");
    let mut changed = fs::read(&picture).expect("a picture");
    *changed.last_mut().expect("its end") ^= 1;
    fs::write(&picture, changed).expect("a changed picture");

    start(&data).expect("a start");

    assert!(scratch.file("harness-before-web-2").is_dir());
}

#[test]
fn a_link_in_the_place_of_the_unfinished_copy_is_not_followed() {
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let own = scratch.file("of-the-user");
    fs::create_dir(&own).expect("a folder of the user");
    fs::write(own.join("file"), "mine").expect("a file of the user");
    symlink(&own, scratch.file("harness-before-web.partial")).expect("a link");

    let refusal = start(&data).expect_err("no start");

    assert!(matches!(&refusal, Refusal::InTheWay(_)), "{refusal:?}");
    assert_eq!(names(&own), ["file"]);
    assert!(!data.join(MARK).exists());
}

#[test]
fn what_cannot_be_copied_is_named_and_nothing_is_left() {
    // TEST_POINT: R22, an unfinished copy stops the start and says why
    let scratch = Scratch::new();
    let data = filled(&scratch);
    let before = bytes(&data);
    let locked = data.join("images/3-3.png");
    fs::write(&locked, "x").expect("a picture");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o0)).expect("a closed file");

    let refusal = start(&data).expect_err("no start");

    let text = refusal.text();
    assert!(
        text.contains("“images/3-3.png” could not be copied"),
        "{text}"
    );
    assert_eq!(names(scratch.path()), ["harness"]);
    assert!(!data.join(MARK).exists());
    fs::remove_file(&locked).expect("the closed file");

    let socket = UnixListener::bind(data.join("s")).expect("a socket");
    let text = start(&data).expect_err("no start").text();
    assert!(
        text.contains("“s” is neither a file nor a folder"),
        "{text}"
    );
    drop(socket);
    fs::remove_file(data.join("s")).expect("the socket");
    assert_eq!(bytes(&data), before);
    start(&data).expect("a start once it can be copied");
}

#[test]
fn an_older_database_put_into_a_marked_folder_is_copied_before_it_is_changed() {
    // TEST_POINT: R22, going back and forth between the builds costs nothing that was said
    let scratch = Scratch::new();
    let data = scratch.file("harness");
    start(&data).expect("a new user");
    last::write(&data);
    let before = bytes(&data);

    start(&data).expect("a start");

    let copy = scratch.file(COPY);
    assert_eq!(bytes(&copy), before);
    assert_eq!(count_of(&copy)[0], count_of(&data)[0]);
}

#[test]
fn looking_at_a_marked_folder_changes_no_byte_and_leaves_nothing() {
    // TEST_POINT: opening a database writes its head, so only a copy of it may be looked at
    let scratch = Scratch::new();
    let data = filled(&scratch);
    start(&data).expect("a start");
    let before = (bytes(&data), names(&data));

    assert!(has_older_threads(&data).expect("an answer"));
    assert_eq!((bytes(&data), names(&data)), before);

    drop(count(&data));
    assert!(!has_older_threads(&data).expect("an answer"));
}

#[test]
fn a_marked_folder_that_cannot_be_looked_at_is_not_opened() {
    // TEST_POINT: R22, no answer is not the answer that nothing has to be copied
    let scratch = Scratch::new();
    let data = scratch.file("harness");
    start(&data).expect("a new user");
    last::write(&data);
    fs::write(data.join(LOOK), "x").expect("a file in the way");
    let before = bytes(&data);

    start(&data).expect_err("no start");

    assert_eq!(bytes(&data), before);
}
