use super::changes::{DiffMode, changed_files};
use super::compare::{SIDE_LIMIT, compare, merge_base};
use super::sides::left_only;
use super::test_repo::TestRepo;

fn subjects(commits: &[super::record::Commit]) -> Vec<&str> {
    let mut s: Vec<&str> = commits.iter().map(|c| c.subject.as_str()).collect();
    s.sort();
    s
}

#[test]
fn cherry_picks_on_each_side_are_equivalent() {
    let r = TestRepo::new("cherry");
    let base = r.commit_file("f.txt", "0\n", "base");
    r.checkout_new("a", &base);
    r.commit_file("ua.txt", "1\n", "only-a");
    let x = r.commit_file("x.txt", "1\n", "X");
    r.checkout_new("b", &base);
    r.commit_file("ub.txt", "1\n", "only-b");
    let y = r.commit_file("y.txt", "1\n", "Y");
    r.git(&["cherry-pick", &x]);
    r.git(&["checkout", "-q", "a"]);
    r.git(&["cherry-pick", &y]);

    let c = compare(&r.path, "a", "b").unwrap();
    assert_eq!(subjects(&c.only_a), ["only-a"]);
    assert_eq!(subjects(&c.only_b), ["only-b"]);
    assert_eq!(subjects(&c.equivalent), ["X", "X", "Y", "Y"]);
    assert_eq!(c.merge_base.as_deref(), Some(base.as_str()));
    assert!(!c.truncated);
    assert_eq!(
        merge_base(&r.path, "a", "b").unwrap().as_deref(),
        Some(base.as_str())
    );

    let left = left_only(&r.path, "a", "b").unwrap();
    assert!(c.only_a.iter().all(|k| left.contains(&k.hash)));
    assert!(c.only_b.iter().all(|k| !left.contains(&k.hash)));
}

#[test]
fn unrelated_histories_have_no_merge_base() {
    let r = TestRepo::new("unrelated");
    r.commit_file("a.txt", "a\n", "a");
    r.git(&["checkout", "-q", "--orphan", "other"]);
    r.commit_file("b.txt", "b\n", "b");
    assert_eq!(merge_base(&r.path, "main", "other").unwrap(), None);
}

#[test]
fn sides_are_truncated_at_the_limit() {
    let r = TestRepo::new("truncate");
    r.commit_file("f.txt", "0\n", "base");
    let mut stream = String::from("reset refs/heads/big\nfrom refs/heads/main\n");
    for i in 0..SIDE_LIMIT + 1 {
        stream += &format!(
            "commit refs/heads/big\ncommitter T <t@example.com> {} +0000\ndata 1\nc\n",
            1_700_000_000 + i
        );
    }
    r.git_stdin(&["fast-import", "--quiet"], stream.as_bytes());
    let c = compare(&r.path, "main", "big").unwrap();
    assert_eq!(c.only_b.len(), SIDE_LIMIT);
    assert!(c.truncated);
    assert!(c.only_a.is_empty());
}

#[test]
fn changed_files_since_merge_base_differs_from_now() {
    let r = TestRepo::new("modes");
    let base = r.commit_file("f.txt", "0\n", "base");
    r.checkout_new("feature", &base);
    r.commit_file("feat.txt", "1\n", "feat");
    r.git(&["checkout", "-q", "main"]);
    r.commit_file("moved.txt", "something else entirely\n", "main moved");

    let paths = |mode| {
        let mut v: Vec<(char, String)> = changed_files(&r.path, "main", "feature", mode)
            .unwrap()
            .into_iter()
            .map(|f| (f.status, f.path))
            .collect();
        v.sort();
        v
    };
    assert_eq!(
        paths(DiffMode::SinceMergeBase),
        [('A', "feat.txt".to_string())]
    );
    assert_eq!(
        paths(DiffMode::Now),
        [
            ('A', "feat.txt".to_string()),
            ('D', "moved.txt".to_string())
        ]
    );
}

#[test]
fn renames_are_detected_in_changed_files() {
    let r = TestRepo::new("rename");
    let content = "line one\nline two\nline three\nline four\n";
    let base = r.commit_file("old name.txt", content, "base");
    r.checkout_new("feature", &base);
    r.git(&["mv", "old name.txt", "новое имя.txt"]);
    r.git(&["commit", "-q", "-m", "mv"]);
    let files = changed_files(&r.path, "main", "feature", DiffMode::SinceMergeBase).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!((files[0].status, files[0].score), ('R', 100));
    assert_eq!(
        (files[0].path.as_str(), files[0].old_path.as_deref()),
        ("новое имя.txt", Some("old name.txt"))
    );
}
