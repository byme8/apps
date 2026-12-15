use std::collections::HashMap;
use std::path::Path;

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlobRef {
    pub mode: String,
    pub id: String,
}

#[derive(Debug, Clone, Default)]
pub struct Conflict {
    pub path: String,
    pub kind: String,
    pub message: String,
    pub base: Option<BlobRef>,
    pub ours: Option<BlobRef>,
    pub theirs: Option<BlobRef>,
}

#[derive(Debug, Clone, Default)]
pub struct MergePrediction {
    pub conflicts: Vec<Conflict>,
}

#[derive(Default)]
struct Index {
    list: Vec<Conflict>,
    by_path: HashMap<String, usize>,
}

impl Index {
    fn entry_mut(&mut self, path: &str) -> &mut Conflict {
        let i = match self.by_path.get(path) {
            Some(&i) => i,
            None => {
                self.list.push(Conflict {
                    path: path.to_string(),
                    ..Default::default()
                });
                self.by_path.insert(path.to_string(), self.list.len() - 1);
                self.list.len() - 1
            }
        };
        &mut self.list[i]
    }
}

fn parse_stage(entry: &str, index: &mut Index) {
    let Some((info, path)) = entry.split_once('\t') else {
        return;
    };
    let mut f = info.split(' ');
    let (Some(mode), Some(id), Some(stage)) = (f.next(), f.next(), f.next()) else {
        return;
    };
    let blob = Some(BlobRef {
        mode: mode.to_string(),
        id: id.to_string(),
    });
    let c = index.entry_mut(path);
    match stage {
        "1" => c.base = blob,
        "2" => c.ours = blob,
        "3" => c.theirs = blob,
        _ => {}
    }
}

fn parse_kind(type_token: &str) -> Option<String> {
    let inner = type_token.strip_prefix("CONFLICT (")?.strip_suffix(')')?;
    Some(inner.to_string())
}

fn parse(out: &[u8]) -> MergePrediction {
    let tokens: Vec<String> = out.split(|b| *b == 0).map(cmd::lossy).collect();
    let mut index = Index::default();
    let mut i = 1;
    while i < tokens.len() && !tokens[i].is_empty() {
        parse_stage(&tokens[i], &mut index);
        i += 1;
    }
    i += 1;
    while i < tokens.len() {
        let Ok(count) = tokens[i].parse::<usize>() else {
            break;
        };
        let end = i + 1 + count;
        if end + 1 >= tokens.len() {
            break;
        }
        let paths = &tokens[i + 1..end];
        if let Some(kind) = parse_kind(&tokens[end]) {
            let message = tokens[end + 1].trim().to_string();
            for p in paths {
                let c = index.entry_mut(p);
                c.kind = kind.clone();
                c.message = message.clone();
            }
        }
        i = end + 2;
    }
    MergePrediction {
        conflicts: index.list,
    }
}

pub fn predict(repo: &Path, a: &str, b: &str) -> GitResult<MergePrediction> {
    let args = [
        "merge-tree",
        "--write-tree",
        "--messages",
        "--allow-unrelated-histories",
        "-z",
        "--end-of-options",
        a,
        b,
    ];
    let (_, out) = cmd::output_codes(repo, &args, &[0, 1])?;
    Ok(parse(&out))
}

#[cfg(test)]
#[path = "merge_tests.rs"]
mod tests;
