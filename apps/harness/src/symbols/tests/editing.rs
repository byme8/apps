use std::path::Path;

use super::support::{Sample, change};
use crate::process;
use crate::symbols::edit::Change;

const ONE: &str = "fn one() {\n    let a = 1;\n}\n\nfn other() {\n    let b = 1;\n}\n";
const TWO: &str = "fn two() {\n    let a = 2;\n}\n";

fn sample() -> Sample {
    Sample::of(&[("one.rs", ONE), ("two.rs", TWO)])
}

#[test]
fn one_call_changes_two_files_and_gives_the_new_marks() {
    let sample = sample();
    let changes = [
        change(sample.marked("one.rs#one"), "1", "10"),
        change(sample.marked("two.rs#two"), "2", "20"),
    ];

    let edited = sample.edit(&changes).expect("an edit");

    assert!(!edited.failed);
    assert_eq!(edited.files.len(), 2);
    assert_eq!(sample.scratch.text("one.rs"), ONE.replacen('1', "10", 1));
    assert_eq!(sample.scratch.text("two.rs"), TWO.replacen('2', "20", 1));
    assert!(edited.text.contains(&sample.marked("one.rs#one")));
}

#[test]
fn an_old_mark_writes_nothing_and_gives_the_present_text_and_mark() {
    let sample = sample();
    let old = sample.marked("one.rs#one");
    let fresh = sample.marked("two.rs#two");
    sample
        .edit(&[change(old.clone(), "1", "10")])
        .expect("the first edit");
    let before = sample.scratch.text("one.rs");

    let refused = sample
        .edit(&[change(fresh, "2", "20"), change(old, "10", "11")])
        .expect_err("a refusal");

    assert!(refused.starts_with("Nothing was written."), "{refused}");
    assert!(refused.contains("let a = 10;"), "{refused}");
    assert!(refused.contains(&sample.marked("one.rs#one")), "{refused}");
    assert_eq!(sample.scratch.text("one.rs"), before);
    assert_eq!(sample.scratch.text("two.rs"), TWO);
}

#[test]
fn a_change_elsewhere_in_the_file_leaves_a_mark_good() {
    let sample = sample();
    let mark = sample.marked("one.rs#one");
    let other = sample.marked("one.rs#other");
    sample
        .edit(&[change(other, "let b = 1;", "let b = 1;\n    let c = 3;")])
        .expect("the first edit");

    sample
        .edit(&[change(mark, "1", "10")])
        .expect("an edit with the mark from before");

    let text = sample.scratch.text("one.rs");
    assert!(text.contains("let a = 10;") && text.contains("let c = 3;"));
}

#[test]
fn a_missing_brace_is_written_and_its_line_named() {
    let sample = sample();
    let address = sample.marked("two.rs#two");

    let edited = sample
        .edit(&[Change::Replace {
            address,
            text: "fn two() {\n    if true {\n}".to_string(),
        }])
        .expect("an edit");

    assert!(
        edited.text.contains("Syntax error in two.rs, line"),
        "{}",
        edited.text
    );
    assert!(sample.scratch.text("two.rs").contains("if true {"));
}

#[test]
fn a_file_that_git_ignores_is_not_created() {
    let sample = Sample::of(&[(".gitignore", "__*\n")]);
    let made = process::program(Path::new("git"))
        .args(["init", "--quiet"])
        .current_dir(sample.scratch.path())
        .status();
    assert!(made.expect("git").success());
    let create = |path: &str| Change::Create {
        path: path.to_string(),
        text: "fn a() {}\n".to_string(),
    };

    let refused = sample.edit(&[create("__a.rs")]).expect_err("a refusal");
    let edited = sample.edit(&[create("a.rs")]).expect("a new file");

    assert!(refused.contains("Make it with Write."), "{refused}");
    assert!(!sample.scratch.file("__a.rs").exists());
    assert!(!edited.failed);
    assert_eq!(sample.scratch.text("a.rs"), "fn a() {}\n");
}

#[test]
fn a_file_renamed_in_letter_case_only_is_still_found() {
    let sample = sample();
    sample.marked("one.rs#one");
    let (old, new) = (sample.scratch.file("one.rs"), sample.scratch.file("One.rs"));
    std::fs::rename(old, new).expect("a new name");

    let address = sample.marked("One.rs#one");
    let edited = sample.edit(&[change(address, "1", "10")]).expect("an edit");

    assert!(!edited.failed);
    assert!(sample.scratch.text("One.rs").contains("let a = 10;"));
}

#[test]
fn a_file_that_was_not_approved_is_not_written() {
    let sample = sample();
    let changes = [change(sample.marked("two.rs#two"), "2", "20")];

    let refused = sample.index.edit(sample.scratch.path(), &changes, &[]);

    assert!(refused.is_err_and(|text| text.starts_with("Nothing was written.")));
    assert_eq!(sample.scratch.text("two.rs"), TWO);
}
