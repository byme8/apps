use super::stage::{commit, delete_untracked, discard, stage, unstage};
use super::test_repo::TestRepo;

// TEST_POINT: pathspec magic characters in a selected name must not reach a sibling file.
#[test]
fn discard_and_clean_take_paths_literally() {
    let r = TestRepo::new("literal_paths");
    r.write("a[1].txt", "one\n");
    r.commit_file("a1.txt", "one\n", "base");
    r.write("a[1].txt", "changed\n");
    r.write("a1.txt", "changed\n");
    discard(&r.path, &["a[1].txt".into()]).unwrap();
    assert_eq!(
        r.git(&["status", "--porcelain", "--", "a1.txt"]),
        "M a1.txt"
    );
    assert_eq!(
        r.git(&[
            "--literal-pathspecs",
            "status",
            "--porcelain",
            "--",
            "a[1].txt"
        ]),
        ""
    );

    r.write("b[1].txt", "new\n");
    r.write("b1.txt", "new\n");
    delete_untracked(&r.path, &["b[1].txt".into()]).unwrap();
    assert!(!r.path.join("b[1].txt").exists());
    assert!(r.path.join("b1.txt").exists());
}

// TEST_POINT: a message whose first line starts with `#` is kept, not stripped as a comment.
#[test]
fn commit_keeps_hash_leading_message() {
    let r = TestRepo::new("hash_message");
    r.write("f.txt", "x\n");
    stage(&r.path, &["f.txt".into()]).unwrap();
    commit(&r.path, "#123 fix\n\n# keep this line too\n").unwrap();
    assert_eq!(r.git(&["log", "-1", "--format=%s"]), "#123 fix");
    assert_eq!(r.git(&["log", "-1", "--format=%b"]), "# keep this line too");
}

// TEST_POINT: stage all and unstage all go through stdin, so a list past the Windows argv limit works.
#[test]
fn stage_and_unstage_many_paths_through_stdin() {
    let r = TestRepo::new("many_paths");
    r.commit_file("seed.txt", "seed\n", "base");
    let paths: Vec<String> = (0..3000)
        .map(|i| format!("a_rather_long_directory_name/file_number_{i:04}_[x].txt"))
        .collect();
    for p in &paths {
        r.write(p, "content\n");
    }
    stage(&r.path, &paths).unwrap();
    let staged = r.git(&["diff", "--cached", "--name-only"]);
    assert_eq!(staged.lines().count(), 3000);
    unstage(&r.path, &paths).unwrap();
    assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "");
}
