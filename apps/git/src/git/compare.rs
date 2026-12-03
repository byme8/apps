use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::cmd::{self, GitResult};
use super::record::{Commit, format_marked_arg, parse_marked};

pub const SIDE_LIMIT: usize = 5_000;

#[derive(Debug, Clone, Default)]
pub struct Comparison {
    pub only_a: Vec<Commit>,
    pub only_b: Vec<Commit>,
    pub equivalent: Vec<Commit>,
    pub merge_base: Option<String>,
    pub truncated: bool,
}

pub fn merge_base(repo: &Path, a: &str, b: &str) -> GitResult<Option<String>> {
    let (code, out) = cmd::output_codes(repo, &["merge-base", "--end-of-options", a, b], &[0, 1])?;
    Ok((code == 0).then(|| cmd::lossy(&out).trim().to_string()))
}

pub fn compare(repo: &Path, a: &str, b: &str) -> GitResult<Comparison> {
    let range = format!("{a}...{b}");
    let format = format_marked_arg();
    let mut result = Comparison {
        merge_base: merge_base(repo, a, b)?,
        ..Default::default()
    };
    let stop = AtomicBool::new(false);
    cmd::stream_records(
        repo,
        &[
            "log",
            "--left-right",
            "--cherry-mark",
            "--topo-order",
            "-z",
            "--decorate=full",
            &format,
            "--end-of-options",
            &range,
            "--",
        ],
        &stop,
        |record| {
            let Some((mark, commit)) = parse_marked(record) else {
                return;
            };
            let side = match mark {
                '<' => &mut result.only_a,
                '>' => &mut result.only_b,
                _ => &mut result.equivalent,
            };
            if side.len() < SIDE_LIMIT {
                side.push(commit);
            } else {
                result.truncated = true;
            }
        },
    )?;
    Ok(result)
}
