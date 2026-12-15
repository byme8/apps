use super::test_repo::TestRepo;
use super::workspace::{Kind, WORKTREES_LABEL, scan};
use super::worktree::{parse_linked, parse_main};

fn rows(root: &std::path::Path) -> Vec<(String, usize, Kind)> {
    scan(root)
        .into_iter()
        .map(|r| (r.label, r.depth, r.kind))
        .collect()
}

#[test]
fn a_repository_with_linked_worktrees_gets_a_worktrees_node() {
    let r = TestRepo::new("ws_worktrees");
    r.commit_file("f.txt", "base\n", "base");
    let root = r.path.parent().unwrap().to_path_buf();
    let inside = r.path.join(".worktrees").join("inner");
    let outside = root.join("outer");
    r.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "inner",
        &inside.to_string_lossy(),
    ]);
    r.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "outer",
        &outside.to_string_lossy(),
    ]);

    assert_eq!(
        rows(&root),
        vec![
            ("repo".into(), 0, Kind::Repo),
            (WORKTREES_LABEL.into(), 1, Kind::Worktrees),
            ("inner".into(), 2, Kind::Worktree),
            ("outer".into(), 2, Kind::Worktree),
        ]
    );
}

#[test]
fn a_repository_without_linked_worktrees_has_no_worktrees_node() {
    let r = TestRepo::new("ws_no_worktrees");
    r.commit_file("f.txt", "base\n", "base");
    let root = r.path.parent().unwrap().to_path_buf();
    assert_eq!(rows(&root), vec![("repo".into(), 0, Kind::Repo)]);
}

#[test]
fn a_removed_worktree_folder_is_not_listed() {
    // TEST_POINT: a worktree whose folder was deleted by hand stays registered until pruned; opening it would fail.
    let r = TestRepo::new("ws_worktree_gone");
    r.commit_file("f.txt", "base\n", "base");
    let root = r.path.parent().unwrap().to_path_buf();
    let gone = root.join("gone");
    r.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "gone",
        &gone.to_string_lossy(),
    ]);
    std::fs::remove_dir_all(&gone).unwrap();
    assert_eq!(rows(&root), vec![("repo".into(), 0, Kind::Repo)]);
}

#[test]
fn the_main_worktree_is_the_first_record_unless_bare() {
    let porcelain =
        b"worktree /r\0HEAD 1\0branch refs/heads/main\0\0worktree /w\0HEAD 2\0detached\0\0";
    let main = parse_main(porcelain).unwrap();
    assert_eq!(main.file_name().unwrap(), "r");
    assert!(parse_main(b"worktree /bare\0bare\0\0worktree /w\0HEAD 2\0\0").is_none());
}

#[test]
fn parsing_skips_the_main_bare_and_prunable_worktrees() {
    let porcelain = b"worktree /r\0HEAD 1\0branch refs/heads/main\0\0\
worktree /r/.worktrees/a\0HEAD 2\0branch refs/heads/a\0\0\
worktree /gone\0HEAD 3\0detached\0prunable gitdir file points to non-existent location\0\0\
worktree /b\0HEAD 4\0detached\0\0";
    let names: Vec<String> = parse_linked(porcelain)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["a", "b"]);
    assert!(parse_linked(b"worktree /bare\0bare\0\0").is_empty());
}
