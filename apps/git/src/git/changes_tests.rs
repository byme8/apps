use super::*;

fn nul(tokens: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for t in tokens {
        bytes.extend_from_slice(t.as_bytes());
        bytes.push(0);
    }
    bytes
}

fn change(status: char, score: u32, path: &str, old: Option<&str>) -> FileChange {
    FileChange {
        status,
        score,
        path: path.into(),
        old_path: old.map(str::to_string),
    }
}

#[test]
fn modified_added_deleted() {
    let files = parse_name_status(&nul(&["M", "a.rs", "A", "b.rs", "D", "c.rs"]));
    assert_eq!(
        files,
        [
            change('M', 0, "a.rs", None),
            change('A', 0, "b.rs", None),
            change('D', 0, "c.rs", None)
        ]
    );
}

#[test]
fn rename_keeps_score_and_old_path() {
    let files = parse_name_status(&nul(&["R100", "old.rs", "new.rs", "R075", "x.rs", "y.rs"]));
    assert_eq!(
        files,
        [
            change('R', 100, "new.rs", Some("old.rs")),
            change('R', 75, "y.rs", Some("x.rs"))
        ]
    );
}

#[test]
fn copy_has_old_path() {
    let files = parse_name_status(&nul(&["C080", "src.rs", "dst.rs", "M", "z.rs"]));
    assert_eq!(
        files,
        [
            change('C', 80, "dst.rs", Some("src.rs")),
            change('M', 0, "z.rs", None)
        ]
    );
}

#[test]
fn unusual_paths() {
    let files = parse_name_status(&nul(&[
        "M",
        "a b/é ü.txt",
        "R090",
        "we\nird",
        "日本 語.txt",
    ]));
    assert_eq!(
        files,
        [
            change('M', 0, "a b/é ü.txt", None),
            change('R', 90, "日本 語.txt", Some("we\nird"))
        ]
    );
}

#[test]
fn truncated_record_is_dropped() {
    assert_eq!(
        parse_name_status(&nul(&["M", "a", "R100", "old"])),
        [change('M', 0, "a", None)]
    );
    assert!(parse_name_status(b"").is_empty());
}

#[test]
fn range_by_mode() {
    assert_eq!(range("a", "b", DiffMode::SinceMergeBase), "a...b");
    assert_eq!(range("a", "b", DiffMode::Now), "a..b");
}
