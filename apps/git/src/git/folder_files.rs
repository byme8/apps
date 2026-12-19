//! Every file under a folder that is not a Git repository, read from disk: the file list search
//! uses there. `.git`, symbolic links and folders that are repositories of their own are skipped.

use std::fs;
use std::path::Path;

/// More files than this and the rest are left out, so a huge folder cannot stall search.
pub const MAX_FILES: usize = 200_000;

fn holds_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
}

fn walk(root: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(read) = fs::read_dir(root.join(rel)) else {
        return;
    };
    let mut entries: Vec<_> = read.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= MAX_FILES {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name == ".git" {
            continue;
        }
        let Ok(kind) = e.file_type() else { continue };
        let child = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        if kind.is_dir() {
            if !holds_repo(&e.path()) {
                walk(root, &child, out);
            }
        } else if kind.is_file() {
            out.push(child);
        }
    }
}

pub fn folder_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk(root, "", &mut out);
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_repositories_and_git_folders_are_left_out() {
        // TEST_POINT: search in a plain folder lists its own files only, never a nested repository's.
        let dir = std::env::temp_dir().join(format!("agit-folder-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::create_dir_all(dir.join("repo/.git")).unwrap();
        fs::write(dir.join("top.txt"), "").unwrap();
        fs::write(dir.join("a/b/deep.txt"), "").unwrap();
        fs::write(dir.join("repo/inside.txt"), "").unwrap();
        let got = folder_files(&dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(got, vec!["a/b/deep.txt".to_string(), "top.txt".to_string()]);
    }
}
