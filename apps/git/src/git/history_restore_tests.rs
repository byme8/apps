use super::history::Kind;
use super::history_restore::Target;
use super::history_tests::Track;
use super::test_repo::TestRepo;

fn text(r: &TestRepo, path: &str) -> Option<String> {
    std::fs::read_to_string(r.path.join(path)).ok()
}

// TEST_POINT: a restore is the one feature here that overwrites files: it must do exactly what was asked, leave git's state alone and be undoable.
#[test]
fn restoring_everything_changes_only_files_and_can_be_undone() {
    let r = TestRepo::new("restore_all");
    r.commit_file("a.txt", "1\n", "base");
    r.write("note.txt", "n\n");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "2\n");
    let first = track.look(None).unwrap().id;
    r.git(&["add", "a.txt"]);
    r.write("a.txt", "3\n");
    r.write("new/b.txt", "b\n");
    std::fs::remove_file(r.path.join("note.txt")).unwrap();
    let second = track.look(None).unwrap().id;

    let git_state = || (r.git(&["rev-parse", "HEAD"]), r.git(&["ls-files", "-s"]));
    let before = git_state();
    let plan = track.plan(&Target::Step(first)).unwrap();
    assert_eq!(plan.deletes, ["new/b.txt"]);
    assert!(track.restore(&plan).is_empty());
    assert_eq!(text(&r, "a.txt").as_deref(), Some("2\n"));
    assert_eq!(text(&r, "note.txt").as_deref(), Some("n\n"));
    assert_eq!(text(&r, "new/b.txt"), None);
    assert_eq!(track.history.steps.last().unwrap().kind, Kind::Restore);

    let undo = track.plan(&Target::Step(second)).unwrap();
    assert!(track.restore(&undo).is_empty());
    assert_eq!(text(&r, "a.txt").as_deref(), Some("3\n"));
    assert_eq!(text(&r, "note.txt"), None);
    assert_eq!(text(&r, "new/b.txt").as_deref(), Some("b\n"));
    assert_eq!(git_state(), before);
}

// TEST_POINT: a committed version is read from git, which stores LF; writing that as it is would change every line on Windows.
#[test]
fn a_committed_file_comes_back_with_its_checked_out_line_endings() {
    let r = TestRepo::new("restore_crlf");
    r.git(&["config", "core.autocrlf", "true"]);
    r.commit_file("a.txt", "one\r\ntwo\r\n", "base");
    assert_eq!(r.git(&["cat-file", "-s", "HEAD:a.txt"]), "8");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "changed\r\n");
    let step = track.look(None).unwrap().id;
    let path = "a.txt".to_string();
    let before = Target::File {
        step,
        path,
        before: true,
    };
    let plan = track.plan(&before).unwrap();
    assert!(track.restore(&plan).is_empty());
    assert_eq!(text(&r, "a.txt").as_deref(), Some("one\r\ntwo\r\n"));
}

// TEST_POINT: restoring across a switch would write one branch's files over another's.
#[test]
fn a_branch_switch_that_changed_files_blocks_restoring_across_it() {
    let r = TestRepo::new("restore_switch");
    r.commit_file("a.txt", "main\n", "base");
    r.checkout_new("side", "main");
    r.commit_file("a.txt", "side\n", "on side");
    r.write("note.txt", "0\n");
    let mut track = Track::start(r.path.clone());
    r.write("note.txt", "1\n");
    let first = track.look(None).unwrap().id;
    r.write("note.txt", "2\n");
    track.look(None).unwrap();
    r.git(&["add", "note.txt"]);
    r.git(&["commit", "-q", "-m", "note"]);
    assert_eq!(track.look(None).unwrap().kind, Kind::Git);
    assert!(track.plan(&Target::Step(first)).is_some());
    r.git(&["switch", "-q", "main"]);
    assert_eq!(track.look(None).unwrap().kind, Kind::Git);
    assert!(track.plan(&Target::Step(first)).is_none());
}

// TEST_POINT: deleting a file whose bytes were never kept cannot be undone, so it must never happen unasked.
#[test]
fn a_file_whose_content_was_not_kept_is_restored_only_on_request() {
    let r = TestRepo::new("restore_large");
    r.commit_file("a.txt", "1\n", "base");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "2\n");
    r.write("big.bin", &"b".repeat(6 * 1024 * 1024));
    track.look(None).unwrap();
    let plan = track.everything().unwrap();
    assert!(plan.lost.contains("big.bin"));
    assert!(track.restore(&plan.without_lost()).is_empty());
    assert_eq!(text(&r, "a.txt").as_deref(), Some("1\n"));
    assert!(r.path.join("big.bin").exists());
    let asked = track.everything().unwrap();
    assert!(track.restore(&asked).is_empty());
    assert!(!r.path.join("big.bin").exists());
}

// TEST_POINT: an edit made between the confirmation and the write exists nowhere else.
#[test]
fn a_file_edited_after_the_last_comparison_is_not_overwritten() {
    let r = TestRepo::new("restore_race");
    r.commit_file("a.txt", "1\n", "base");
    r.commit_file("b.txt", "1\n", "more");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "2\n");
    r.write("b.txt", "2\n");
    track.look(None).unwrap();
    let plan = track.everything().unwrap();
    r.write("a.txt", "unsaved elsewhere\n");
    assert_eq!(track.restore(&plan), ["a.txt"]);
    assert_eq!(text(&r, "a.txt").as_deref(), Some("unsaved elsewhere\n"));
    assert_eq!(text(&r, "b.txt").as_deref(), Some("1\n"));
}

// TEST_POINT: some tools keep a file's time, so equal size and time do not prove that the recorded content is what would be lost.
#[test]
fn a_file_rewritten_with_the_same_size_and_time_is_not_overwritten() {
    let r = TestRepo::new("restore_same_stamp");
    r.commit_file("a.txt", "1\n", "base");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "2\n");
    track.look(None).unwrap();
    let plan = track.everything().unwrap();
    let file = r.path.join("a.txt");
    let time = std::fs::metadata(&file).unwrap().modified().unwrap();
    r.write("a.txt", "9\n");
    let opened = std::fs::File::options().write(true).open(&file).unwrap();
    opened.set_modified(time).unwrap();
    drop(opened);
    assert_eq!(track.restore(&plan), ["a.txt"]);
    assert_eq!(text(&r, "a.txt").as_deref(), Some("9\n"));
}
