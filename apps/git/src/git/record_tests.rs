use super::*;

fn rec(parents: &str, decor: &str, subject: &str) -> Vec<u8> {
    format!("h1\x1f{parents}\x1fAu Thor\x1fa@e.com\x1f1700000000\x1f{decor}\x1f{subject}")
        .into_bytes()
}

fn label(name: &str, kind: LabelKind) -> RefLabel {
    RefLabel {
        name: name.into(),
        kind,
    }
}

#[test]
fn root_commit_has_no_parents() {
    let c = parse_commit(&rec("", "", "init")).unwrap();
    assert!(c.parents.is_empty());
    assert_eq!(
        (
            c.hash.as_str(),
            c.author.as_str(),
            c.time,
            c.subject.as_str()
        ),
        ("h1", "Au Thor", 1700000000, "init")
    );
}

#[test]
fn one_parent_and_merge_parents() {
    assert_eq!(parse_commit(&rec("p1", "", "s")).unwrap().parents, ["p1"]);
    assert_eq!(
        parse_commit(&rec("p1 p2 p3", "", "s")).unwrap().parents,
        ["p1", "p2", "p3"]
    );
}

#[test]
fn full_decorations_map_to_kinds() {
    let decor =
        "HEAD -> refs/heads/main, tag: refs/tags/v1, refs/remotes/origin/main, refs/heads/dev";
    let c = parse_commit(&rec("p", decor, "s")).unwrap();
    assert_eq!(
        c.refs,
        [
            label("HEAD", LabelKind::Head),
            label("main", LabelKind::Local),
            label("v1", LabelKind::Tag),
            label("origin/main", LabelKind::Remote),
            label("dev", LabelKind::Local),
        ]
    );
}

#[test]
fn stash_and_unknown_refs_are_other() {
    let c = parse_commit(&rec("p", "refs/stash, refs/notes/x", "s")).unwrap();
    assert_eq!(
        c.refs,
        [
            label("refs/stash", LabelKind::Other),
            label("refs/notes/x", LabelKind::Other)
        ]
    );
}

#[test]
fn detached_head_alone() {
    assert_eq!(
        parse_commit(&rec("p", "HEAD", "s")).unwrap().refs,
        [label("HEAD", LabelKind::Head)]
    );
}

#[test]
fn unicode_subject_and_separator_inside_subject() {
    let c = parse_commit(&rec("p", "", "Исправить 日本語 \u{1f600}")).unwrap();
    assert_eq!(c.subject, "Исправить 日本語 \u{1f600}");
    let c = parse_commit(&rec("p", "", "a\x1fb")).unwrap();
    assert_eq!(c.subject, "a\x1fb");
}

#[test]
fn record_after_separator_newline_and_malformed() {
    let mut bytes = b"\n".to_vec();
    bytes.extend(rec("", "", "s"));
    assert_eq!(parse_commit(&bytes).unwrap().hash, "h1");
    assert!(parse_commit(b"onlyhash").is_none());
    assert!(parse_commit(b"\x1f\x1f\x1f\x1f0\x1f\x1fs").is_none());
}

#[test]
fn marked_records_carry_side_mark() {
    for mark in ['<', '>', '='] {
        let mut bytes = format!("{mark}\x1f").into_bytes();
        bytes.extend(rec("p", "", "s"));
        let (m, c) = parse_marked(&bytes).unwrap();
        assert_eq!((m, c.hash.as_str()), (mark, "h1"));
    }
    assert!(parse_marked(b"").is_none());
}
