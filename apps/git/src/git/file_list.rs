use std::path::Path;

use super::cmd::{self, GitResult};

pub fn work_tree_files(repo: &Path) -> GitResult<Vec<String>> {
    let out = cmd::output(repo, &["ls-files", "-z", "-co", "--exclude-standard"])?;
    let mut files: Vec<String> = cmd::split_nul(&out)
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(cmd::lossy)
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}
