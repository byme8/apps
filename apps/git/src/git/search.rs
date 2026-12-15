use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::cmd::{self, GitResult, StreamEnd};
use super::record::{Commit, format_arg, parse_commit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pickaxe {
    Regex,
    Text,
}

pub fn search_changes(
    repo: &Path,
    range: &str,
    pattern: &str,
    mode: Pickaxe,
    cancel: &AtomicBool,
) -> GitResult<(Vec<Commit>, StreamEnd)> {
    let flag = match mode {
        Pickaxe::Regex => format!("-G{pattern}"),
        Pickaxe::Text => format!("-S{pattern}"),
    };
    let format = format_arg();
    let args = [
        "log",
        "--topo-order",
        "-z",
        "--decorate=full",
        "--no-ext-diff",
        &format,
        &flag,
        "--end-of-options",
        range,
        "--",
    ];
    let mut found = Vec::new();
    let end = cmd::stream_records(repo, &args, cancel, |record| {
        found.extend(parse_commit(record));
    })?;
    Ok((found, end))
}
