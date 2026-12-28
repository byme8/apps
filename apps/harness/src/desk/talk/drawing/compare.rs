#[cfg(test)]
mod tests;

use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use similar::udiff::UnifiedHunkHeader;
use similar::{Algorithm, DiffOp, DiffTag, capture_diff_slices_deadline, group_diff_ops};

use crate::link::change::Counts;
use crate::server::event::FileDiff;

const LONGEST: Duration = Duration::from_secs(2);
const AROUND: usize = 3;
const NO_NEWLINE: &str = "\\ No newline at end of file";

pub fn hash_of(diff: &FileDiff) -> u64 {
    let mut hasher = DefaultHasher::new();
    (&diff.path, &diff.old, &diff.new).hash(&mut hasher);
    hasher.finish()
}

struct Side<'a> {
    lines: Vec<&'a str>,
    ends_with_newline: bool,
}

impl<'a> Side<'a> {
    fn of(text: &'a str) -> Self {
        Self {
            lines: text.lines().collect(),
            ends_with_newline: text.ends_with('\n'),
        }
    }

    fn lacks_newline(&self, at: usize) -> bool {
        at + 1 == self.lines.len() && !self.ends_with_newline
    }
}

pub struct Difference<'a> {
    name: String,
    old: Side<'a>,
    new: Side<'a>,
    ops: Vec<DiffOp>,
}

impl<'a> Difference<'a> {
    pub fn of(diff: &'a FileDiff) -> Self {
        Self::within(LONGEST, diff)
    }

    fn within(longest: Duration, diff: &'a FileDiff) -> Self {
        let name = diff.path.file_name().unwrap_or(diff.path.as_os_str());
        let old = Side::of(diff.old.as_deref().unwrap_or_default());
        let new = Side::of(&diff.new);
        let deadline = Some(Instant::now() + longest);
        let ops = capture_diff_slices_deadline(Algorithm::Myers, &old.lines, &new.lines, deadline);
        Self {
            name: name.to_string_lossy().into_owned(),
            old,
            new,
            ops,
        }
    }

    pub fn counts(&self) -> Counts {
        let changed = self.ops.iter().filter(|op| op.tag() != DiffTag::Equal);
        let (added, removed) = changed.fold((0, 0), |(added, removed), op| {
            (added + op.new_range().len(), removed + op.old_range().len())
        });
        Counts {
            added: added as u32,
            removed: removed as u32,
        }
    }

    pub fn patch(&self) -> String {
        let mut patch = format!("--- {0}\n+++ {0}\n", self.name);
        for hunk in group_diff_ops(self.ops.clone(), AROUND) {
            let _ = writeln!(patch, "{}", UnifiedHunkHeader::new(&hunk));
            for op in &hunk {
                self.write(op, &mut patch);
            }
        }
        patch
    }

    fn write(&self, op: &DiffOp, patch: &mut String) {
        let mut line = |sign: char, text: &str, lacks_newline: bool| {
            let _ = writeln!(patch, "{sign}{text}");
            if lacks_newline {
                let _ = writeln!(patch, "{NO_NEWLINE}");
            }
        };
        let (old, new) = (&self.old, &self.new);
        if op.tag() == DiffTag::Equal {
            for (from, to) in op.old_range().zip(op.new_range()) {
                let lacks_newline = old.lacks_newline(from) && new.lacks_newline(to);
                line(' ', new.lines[to], lacks_newline);
            }
            return;
        }
        for at in op.old_range() {
            line('-', old.lines[at], old.lacks_newline(at));
        }
        for at in op.new_range() {
            line('+', new.lines[at], new.lacks_newline(at));
        }
    }
}
