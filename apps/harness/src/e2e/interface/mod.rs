mod card;
mod copying;
mod drafting;
mod sidebar;

use std::path::PathBuf;

use super::fixture::saved;
use crate::store::record::Saved;

const PEN: &str = "icon button \"U+E34C\"";
const PROJECT: &str = "harness-e2e-project";

fn second_folder() -> PathBuf {
    std::env::temp_dir().join("harness-e2e-other")
}

fn two_folders(tabs: &[u64]) -> Saved {
    let mut start = saved(2, tabs);
    start.threads[1].folder = second_folder();
    start
}

fn row(id: u64) -> String {
    format!("thread \"Thread {id}, Fake agent\"")
}
