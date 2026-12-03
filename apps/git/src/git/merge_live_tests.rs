use super::merge::{Conflict, predict};
use super::test_repo::TestRepo;

fn find<'a>(conflicts: &'a [Conflict], path: &str) -> &'a Conflict {
    conflicts
        .iter()
        .find(|c| c.path == path)
        .unwrap_or_else(|| panic!("no conflict for {path}"))
}

fn conflicting_repo() -> TestRepo {
    let r = TestRepo::new("merge");
    r.write("f.txt", "base\n");
    r.write("g.txt", "base\n");
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "base"]);
    r.checkout_new("x", "main");
    r.write("f.txt", "from x\n");
    r.write("g.txt", "changed in x\n");
    r.write("h.txt", "x adds\n");
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "x"]);
    r.checkout_new("y", "main");
    r.write("f.txt", "from y\n");
    r.write("h.txt", "y adds\n");
    r.git(&["rm", "-q", "g.txt"]);
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "y"]);
    r.checkout_new("clean1", "main");
    r.commit_file("p.txt", "p\n", "p");
    r.checkout_new("clean2", "main");
    r.commit_file("q.txt", "q\n", "q");
    r
}

#[test]
fn real_conflicts_are_classified_with_stage_blobs() {
    let r = conflicting_repo();
    let p = predict(&r.path, "x", "y").unwrap();
    assert_eq!(p.conflicts.len(), 3);

    let content = find(&p.conflicts, "f.txt");
    assert_eq!(content.kind, "contents");
    assert!(content.base.is_some() && content.ours.is_some() && content.theirs.is_some());
    assert!(content.message.contains("f.txt"));

    let md = find(&p.conflicts, "g.txt");
    assert_eq!(md.kind, "modify/delete");
    assert!(md.base.is_some() && md.ours.is_some() && md.theirs.is_none());

    let aa = find(&p.conflicts, "h.txt");
    assert_eq!(aa.kind, "contents");
    assert!(aa.base.is_none() && aa.ours.is_some() && aa.theirs.is_some());
}

#[test]
fn clean_pair_predicts_no_conflicts() {
    let r = conflicting_repo();
    assert!(
        predict(&r.path, "clean1", "clean2")
            .unwrap()
            .conflicts
            .is_empty()
    );
}

#[test]
fn unusual_paths_conflict() {
    let r = TestRepo::new("merge_paths");
    let name = "dir/é ü 日本.txt";
    r.commit_file(name, "base\n", "base");
    r.checkout_new("x", "main");
    r.commit_file(name, "x\n", "x");
    r.checkout_new("y", "main");
    r.commit_file(name, "y\n", "y");
    let p = predict(&r.path, "x", "y").unwrap();
    assert_eq!(p.conflicts.len(), 1);
    assert_eq!(
        (p.conflicts[0].path.as_str(), p.conflicts[0].kind.as_str()),
        (name, "contents")
    );
}
