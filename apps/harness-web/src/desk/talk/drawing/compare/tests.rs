use std::path::PathBuf;
use std::time::Duration;

use super::{Difference, hash_of};
use crate::link::change::Counts;
use crate::server::event::FileDiff;

fn diff(old: Option<&str>, new: &str) -> FileDiff {
    FileDiff {
        path: PathBuf::from("/work/b/list.rs"),
        old: old.map(str::to_string),
        new: new.to_string(),
    }
}

fn compared(old: Option<&str>, new: &str) -> ((u32, u32), String) {
    let diff = diff(old, new);
    let difference = Difference::of(&diff);
    let Counts { added, removed } = difference.counts();
    let patch = difference.patch();
    let hunks = patch.strip_prefix("--- list.rs\n+++ list.rs\n");
    ((added, removed), hunks.expect("the plain name").to_string())
}

#[test]
fn only_lines_near_a_change_are_in_the_patch() {
    let old: String = (1..=20).map(|at| format!("{at}\n")).collect();
    let new = old.replace("10\n", "ten\nand more\n");
    let hunk = "@@ -7,7 +7,8 @@\n 7\n 8\n 9\n-10\n+ten\n+and more\n 11\n 12\n 13\n";
    assert_eq!(compared(Some(&old), &new), ((2, 1), hunk.to_string()));
}

#[test]
fn a_new_file_only_has_added_lines() {
    let hunk = "@@ -0,0 +1,2 @@\n+one\n+two\n";
    assert_eq!(compared(None, "one\ntwo\n"), ((2, 0), hunk.to_string()));
}

#[test]
fn a_missing_newline_at_the_end_is_told_and_is_no_change_of_its_own() {
    let told = "\\ No newline at end of file\n";
    let both = format!("@@ -1,2 +1,2 @@\n-one\n+two\n end\n{told}");
    assert_eq!(compared(Some("one\nend"), "two\nend"), ((1, 1), both));
    let longer = format!("@@ -1 +1,2 @@\n one\n+two\n{told}");
    assert_eq!(compared(Some("one"), "one\ntwo"), ((1, 0), longer));
}

#[test]
fn equal_texts_and_other_line_ends_are_no_change() {
    assert_eq!(compared(Some("one\n"), "one\n"), ((0, 0), String::new()));
    let ends = compared(Some("one\r\ntwo\r\n"), "one\ntwo\n");
    assert_eq!(ends, ((0, 0), String::new()));
}

#[test]
fn a_comparison_that_ran_out_of_time_is_coarse_but_whole() {
    let lines = |from: usize| (from..from + 500).map(|at| format!("{}\n", at % 700));
    let (old, new): (String, String) = (lines(0).collect(), lines(90).rev().collect());
    let diff = diff(Some(&old), &new);
    let coarse = Difference::within(Duration::ZERO, &diff);
    let patch = coarse.patch();
    let hunks: Vec<&str> = patch.lines().skip(2).collect();
    let side = |sign: char| hunks.iter().filter(|line| line.starts_with(sign)).count();
    let Counts { added, removed } = coarse.counts();
    assert_eq!((side('+'), side('-')), (added as usize, removed as usize));
    assert_eq!(added, removed);
    assert!(added > 0);
}

#[test]
fn a_new_and_an_empty_file_or_another_path_are_other_diffs() {
    let new = diff(None, "one");
    let empty = diff(Some(""), "one");
    let elsewhere = FileDiff {
        path: PathBuf::from("/work/a/list.rs"),
        ..new.clone()
    };
    assert_eq!(hash_of(&new), hash_of(&new.clone()));
    assert_ne!(hash_of(&new), hash_of(&empty));
    assert_ne!(hash_of(&new), hash_of(&elsewhere));
}
