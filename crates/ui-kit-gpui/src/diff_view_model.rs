use std::collections::HashSet;
use std::ops::Range;
use std::time::{Duration, Instant};

use similar::{Algorithm, DiffTag, capture_diff_slices_deadline};

use crate::diff_view_inline::columns;

pub const NONE: u32 = u32::MAX;
pub const LINE_DIFF_BUDGET: Duration = Duration::from_secs(2);
pub const MIN_FOLD: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffMode {
    SideBySide,
    Unified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Old,
    New,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub changed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Row(u32),
    Fold { start: u32, len: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub old: Range<u32>,
    pub new: Range<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub blocks: Vec<Block>,
    pub old_partner: Vec<u32>,
    pub new_partner: Vec<u32>,
    pub old_len: u32,
    pub new_len: u32,
}

impl Diff {
    pub fn compute<S: AsRef<str>>(old: &[S], new: &[S]) -> Diff {
        let a: Vec<&str> = old.iter().map(AsRef::as_ref).collect();
        let b: Vec<&str> = new.iter().map(AsRef::as_ref).collect();
        let deadline = Instant::now() + LINE_DIFF_BUDGET;
        let ops = capture_diff_slices_deadline(Algorithm::Myers, &a, &b, Some(deadline));
        let mut blocks: Vec<Block> = Vec::new();
        let (mut old_at, mut new_at) = (0u32, 0u32);
        for op in &ops {
            let o = old_at..old_at + op.old_range().len() as u32;
            let n = new_at..new_at + op.new_range().len() as u32;
            (old_at, new_at) = (o.end, n.end);
            if op.tag() == DiffTag::Equal {
                continue;
            }
            match blocks.last_mut() {
                Some(last) if last.old.end == o.start && last.new.end == n.start => {
                    last.old.end = o.end;
                    last.new.end = n.end;
                }
                _ => blocks.push(Block { old: o, new: n }),
            }
        }
        let mut old_partner = vec![NONE; a.len()];
        let mut new_partner = vec![NONE; b.len()];
        for block in &blocks {
            for (o, n) in block.old.clone().zip(block.new.clone()) {
                old_partner[o as usize] = n;
                new_partner[n as usize] = o;
            }
        }
        Diff {
            blocks,
            old_partner,
            new_partner,
            old_len: a.len() as u32,
            new_len: b.len() as u32,
        }
    }

    pub fn counts(&self) -> (u32, u32) {
        self.blocks.iter().fold((0, 0), |(added, removed), b| {
            (added + b.new.len() as u32, removed + b.old.len() as u32)
        })
    }

    pub fn rows(&self, mode: DiffMode) -> Vec<Row> {
        let mut rows = Vec::with_capacity(self.old_len.max(self.new_len) as usize + 16);
        let (mut o, mut n) = (0u32, 0u32);
        let context = |rows: &mut Vec<Row>, o: &mut u32, n: &mut u32, until: u32| {
            while *o < until {
                rows.push(Row {
                    old: Some(*o),
                    new: Some(*n),
                    changed: false,
                });
                *o += 1;
                *n += 1;
            }
        };
        for block in &self.blocks {
            context(&mut rows, &mut o, &mut n, block.old.start);
            match mode {
                DiffMode::SideBySide => {
                    let len = block.old.len().max(block.new.len()) as u32;
                    for i in 0..len {
                        let old = (i < block.old.len() as u32).then_some(block.old.start + i);
                        let new = (i < block.new.len() as u32).then_some(block.new.start + i);
                        rows.push(Row {
                            old,
                            new,
                            changed: true,
                        });
                    }
                }
                DiffMode::Unified => {
                    rows.extend(block.old.clone().map(|i| Row {
                        old: Some(i),
                        new: None,
                        changed: true,
                    }));
                    rows.extend(block.new.clone().map(|i| Row {
                        old: None,
                        new: Some(i),
                        changed: true,
                    }));
                }
            }
            o = block.old.end;
            n = block.new.end;
        }
        context(&mut rows, &mut o, &mut n, self.old_len);
        rows
    }
}

pub fn is_pure(diff: &Diff) -> bool {
    (diff.old_len == 0) != (diff.new_len == 0)
}

#[derive(Clone)]
pub struct PreparedDiff {
    pub(crate) old: Vec<String>,
    pub(crate) new: Vec<String>,
    pub(crate) diff: Diff,
    pub(crate) widest: usize,
}

impl PreparedDiff {
    pub fn from_lines(old: Vec<String>, new: Vec<String>) -> PreparedDiff {
        let diff = Diff::compute(&old, &new);
        let widest = old
            .iter()
            .chain(&new)
            .map(|l| columns(l))
            .max()
            .unwrap_or(0);
        PreparedDiff {
            old,
            new,
            diff,
            widest,
        }
    }
}

pub fn prepare(old: &str, new: &str) -> PreparedDiff {
    let split = |s: &str| s.lines().map(str::to_owned).collect();
    PreparedDiff::from_lines(split(old), split(new))
}

pub fn shown(rows: &[Row], context: u32, collapse: bool, expanded: &HashSet<u32>) -> Vec<Shown> {
    let total = rows.len() as u32;
    let any_change = rows.iter().any(|r| r.changed);
    if !collapse || !any_change {
        return (0..total).map(Shown::Row).collect();
    }
    let mut out = Vec::new();
    let mut i = 0u32;
    while i < total {
        if rows[i as usize].changed {
            out.push(Shown::Row(i));
            i += 1;
            continue;
        }
        let start = i;
        while i < total && !rows[i as usize].changed {
            i += 1;
        }
        let lead = if start == 0 { 0 } else { context };
        let trail = if i == total { 0 } else { context };
        let (hide_from, hide_to) = (start + lead, i.saturating_sub(trail));
        if hide_to > hide_from && hide_to - hide_from >= MIN_FOLD && !expanded.contains(&hide_from)
        {
            out.extend((start..hide_from).map(Shown::Row));
            out.push(Shown::Fold {
                start: hide_from,
                len: hide_to - hide_from,
            });
            out.extend((hide_to..i).map(Shown::Row));
        } else {
            out.extend((start..i).map(Shown::Row));
        }
    }
    out
}

pub fn row_to_shown(rows: usize, shown: &[Shown]) -> Vec<u32> {
    let mut map = vec![NONE; rows];
    for (i, s) in shown.iter().enumerate() {
        match *s {
            Shown::Row(r) => map[r as usize] = i as u32,
            Shown::Fold { start, len } => {
                map[start as usize..(start + len) as usize].fill(i as u32)
            }
        }
    }
    map
}

pub fn change_starts(rows: &[Row], shown: &[Shown]) -> Vec<u32> {
    let changed = |s: &Shown| matches!(s, Shown::Row(r) if rows[*r as usize].changed);
    (0..shown.len())
        .filter(|&i| changed(&shown[i]) && (i == 0 || !changed(&shown[i - 1])))
        .map(|i| i as u32)
        .collect()
}

pub fn find<S: AsRef<str>>(lines: &[S], query: &str) -> Vec<(u32, Range<usize>)> {
    if query.is_empty() {
        return Vec::new();
    }
    let needle = query.to_ascii_lowercase();
    let mut hits = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let hay = line.as_ref().to_ascii_lowercase();
        let mut from = 0;
        while let Some(at) = hay[from..].find(&needle) {
            let start = from + at;
            hits.push((i as u32, start..start + needle.len()));
            from = start + needle.len();
        }
    }
    hits
}

#[cfg(test)]
#[path = "diff_view_model_tests.rs"]
mod tests;
