use super::flow_merge::{StopReason, run};
use super::test_repo::TestRepo;

// TEST_POINT: moving a branch checked out in another worktree would let that worktree revert the merge.
#[test]
fn propagate_stops_at_a_branch_checked_out_elsewhere() {
    let r = TestRepo::new("flow_worktree");
    r.commit_file("f.txt", "base\n", "base");
    r.git(&["branch", "target"]);
    let wt = r.path.parent().unwrap().join("other_wt");
    r.git(&["worktree", "add", "-q", &wt.to_string_lossy(), "target"]);
    let before = r.git(&["rev-parse", "target"]);
    r.checkout_new("feature", "main");
    r.commit_file("g.txt", "new\n", "feature work");

    let report = run(&r.path, &[("feature".into(), "target".into())]);
    let stop = report.stopped.expect("propagation stops");
    match stop.reason {
        StopReason::Failed(message) => {
            assert!(message.contains("another worktree"), "{message}");
            assert!(message.contains("other_wt"), "{message}");
        }
        other => panic!("unexpected stop: {other:?}"),
    }
    assert_eq!(r.git(&["rev-parse", "target"]), before);
}
