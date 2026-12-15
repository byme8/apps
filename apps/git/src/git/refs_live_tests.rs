use super::refs::{self, RefKind};
use super::repo;
use super::test_repo::TestRepo;

#[test]
fn upstream_tracking_gone_remote_and_tags() {
    let r = TestRepo::new("refs");
    let base = r.commit_file("f.txt", "0\n", "base");
    r.git(&["branch", "other"]);
    r.commit_file("f.txt", "1\n", "ahead one");
    r.git(&["branch", "--set-upstream-to=other", "main"]);
    r.git(&["checkout", "-q", "other"]);
    r.commit_file("g.txt", "1\n", "other one");
    r.commit_file("g.txt", "2\n", "other two");
    r.git(&["checkout", "-q", "main"]);
    r.git(&["branch", "orphaned", &base]);
    r.git(&["config", "remote.origin.url", "nowhere"]);
    r.git(&[
        "config",
        "remote.origin.fetch",
        "+refs/heads/*:refs/remotes/origin/*",
    ]);
    r.git(&["config", "branch.orphaned.remote", "origin"]);
    r.git(&["config", "branch.orphaned.merge", "refs/heads/zzz"]);
    r.git(&["update-ref", "refs/remotes/origin/main", &base]);
    r.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
    r.git(&["tag", "light"]);
    r.git(&["tag", "-a", "v1", "-m", "annotated"]);

    let list = refs::list(&r.path).unwrap();
    let main = list.locals.iter().find(|x| x.name == "main").unwrap();
    assert_eq!(main.upstream.as_deref(), Some("other"));
    assert_eq!((main.ahead, main.behind, main.is_head), (1, 2, true));
    let orphaned = list.locals.iter().find(|x| x.name == "orphaned").unwrap();
    assert!(orphaned.upstream_gone && !orphaned.is_head);
    assert_eq!(
        list.remotes
            .iter()
            .map(|x| x.name.as_str())
            .collect::<Vec<_>>(),
        ["origin/main"]
    );
    let mut names: Vec<&str> = list.tags.iter().map(|x| x.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["light", "v1"]);
    assert!(list.tags.iter().all(|x| x.kind == RefKind::Tag));
}

#[test]
fn head_attached_detached_and_unborn() {
    let r = TestRepo::new("head");
    let h = repo::head(&r.path).unwrap();
    assert!(h.hash.is_none());
    assert_eq!(h.branch.as_deref(), Some("main"));

    let c = r.commit_file("f.txt", "0\n", "c");
    let h = repo::head(&r.path).unwrap();
    assert_eq!(
        (h.hash.as_deref(), h.branch.as_deref()),
        (Some(c.as_str()), Some("main"))
    );

    r.git(&["checkout", "-q", "--detach"]);
    let h = repo::head(&r.path).unwrap();
    assert_eq!(
        (h.hash.as_deref(), h.branch.as_deref()),
        (Some(c.as_str()), None)
    );
}
