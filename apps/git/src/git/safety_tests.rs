use std::path::Path;

use super::changes::{DiffMode, changed_files};
use super::commit::details;
use super::compare::compare;
use super::content::file_at;
use super::test_repo::TestRepo;

fn files_named_x(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if entry.file_name() == ".git" {
            continue;
        }
        if path.is_dir() {
            files_named_x(&path, found);
        } else if entry.file_name() == "x" {
            found.push(path);
        }
    }
}

#[test]
fn ref_named_like_an_option_is_a_revision() {
    let r = TestRepo::new("option_ref");
    let c = r.commit_file("f.txt", "content\n", "subject");
    r.git(&["update-ref", "refs/heads/--output=x", &c]);
    let evil = "--output=x";

    let cmp = compare(&r.path, evil, "main").unwrap();
    assert!(cmp.only_a.is_empty() && cmp.only_b.is_empty());
    assert_eq!(details(&r.path, evil).unwrap().message, "subject");
    assert_eq!(
        file_at(&r.path, evil, "f.txt").unwrap().text().as_deref(),
        Some("content\n")
    );
    assert!(
        changed_files(&r.path, evil, "main", DiffMode::Now)
            .unwrap()
            .is_empty()
    );

    let mut found = Vec::new();
    files_named_x(&r.path, &mut found);
    files_named_x(Path::new("."), &mut found);
    assert!(found.is_empty(), "stray file created: {found:?}");
}
