use super::ops::{CherryPick, cherry_pick, cherry_pick_abort, push};
use super::test_repo::TestRepo;

// TEST_POINT: push follows branch.<b>.merge, so an upstream with another name gets the commits.
#[test]
fn push_goes_to_the_configured_upstream_branch() {
    let r = TestRepo::new("push_upstream");
    let remote = r.path.parent().unwrap().join("remote.git");
    let remote = remote.to_string_lossy().into_owned();
    r.git(&["init", "-q", "--bare", &remote]);
    r.git(&["remote", "add", "origin", &remote]);
    r.commit_file("f.txt", "1\n", "first");
    r.git(&["push", "-q", "-u", "origin", "main:trunk"]);
    let head = r.commit_file("f.txt", "2\n", "second");

    push(&r.path, "main", true).unwrap();
    let refs = r.git(&["ls-remote", "--heads", "origin"]);
    assert_eq!(refs, format!("{head}\trefs/heads/trunk"));
}

// TEST_POINT: an empty cherry-pick leaves CHERRY_PICK_HEAD; it must come back as abortable.
#[test]
fn empty_cherry_pick_is_reported_as_in_progress() {
    let r = TestRepo::new("empty_pick");
    r.commit_file("base.txt", "base\n", "base");
    let picked = r.commit_file("f.txt", "same\n", "on main");
    r.checkout_new("side", "main~1");
    r.commit_file("f.txt", "same\n", "on side");

    assert_eq!(
        cherry_pick(&r.path, &picked).unwrap(),
        CherryPick::Conflicted(Vec::new())
    );
    cherry_pick_abort(&r.path).unwrap();
    assert_eq!(r.git(&["log", "-1", "--format=%s"]), "on side");
}
