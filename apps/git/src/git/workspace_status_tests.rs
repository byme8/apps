use super::test_repo::TestRepo;
use super::workspace_status::{parse_shortstat, read};

#[test]
fn shortstat_reads_insertions_and_deletions() {
    let both = " 3 files changed, 10 insertions(+), 2 deletions(-)\n";
    assert_eq!(parse_shortstat(both), (10, 2));
    assert_eq!(parse_shortstat(" 1 file changed, 1 insertion(+)\n"), (1, 0));
    assert_eq!(parse_shortstat(" 1 file changed, 4 deletions(-)\n"), (0, 4));
    assert_eq!(parse_shortstat(""), (0, 0));
}

#[test]
fn status_counts_staged_and_unstaged_lines_against_head() {
    let r = TestRepo::new("ws_lines");
    r.commit_file("a.txt", "one\ntwo\nthree\n", "base");
    r.write("a.txt", "one\nTWO\nthree\nfour\n");
    r.write("b.txt", "staged\n");
    r.git(&["add", "b.txt"]);
    let s = read(&r.path).unwrap();
    assert_eq!((s.changes, s.added, s.removed), (2, 3, 1));
}
