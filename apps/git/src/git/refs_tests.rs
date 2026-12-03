use super::*;

fn rec(full: &str, upstream: &str, track: &str, head: &str) -> String {
    format!("{full}\x1fabc123\x1f\x1f{upstream}\x1f{track}\x1f{head}\x1f1700000000")
}

#[test]
fn local_with_upstream_ahead_and_behind() {
    let r = parse_ref(&rec(
        "refs/heads/feature/x",
        "origin/feature/x",
        "ahead 2, behind 3",
        "*",
    ))
    .unwrap();
    assert_eq!((r.kind, r.name.as_str()), (RefKind::Local, "feature/x"));
    assert_eq!(r.upstream.as_deref(), Some("origin/feature/x"));
    assert_eq!(
        (r.ahead, r.behind, r.upstream_gone, r.is_head),
        (2, 3, false, true)
    );
}

#[test]
fn only_ahead_or_only_behind() {
    let a = parse_ref(&rec("refs/heads/a", "o/a", "ahead 4", "")).unwrap();
    let b = parse_ref(&rec("refs/heads/b", "o/b", "behind 7", "")).unwrap();
    assert_eq!((a.ahead, a.behind, a.is_head), (4, 0, false));
    assert_eq!((b.ahead, b.behind), (0, 7));
}

#[test]
fn gone_upstream() {
    let r = parse_ref(&rec("refs/heads/old", "origin/old", "gone", "")).unwrap();
    assert!(r.upstream_gone);
    assert_eq!((r.ahead, r.behind), (0, 0));
}

#[test]
fn no_upstream() {
    let r = parse_ref(&rec("refs/heads/solo", "", "", "")).unwrap();
    assert!(r.upstream.is_none() && !r.upstream_gone);
}

#[test]
fn remote_and_remote_head_alias() {
    let r = parse_ref(&rec("refs/remotes/origin/main", "", "", "")).unwrap();
    assert_eq!((r.kind, r.name.as_str()), (RefKind::Remote, "origin/main"));
    assert!(parse_ref(&rec("refs/remotes/origin/HEAD", "", "", "")).is_none());
}

#[test]
fn annotated_tag_with_peeled_object() {
    let record = "refs/tags/v1.0\x1ftagobj\x1fcommitobj\x1f\x1f\x1f\x1f1700000000";
    let r = parse_ref(record).unwrap();
    assert_eq!(
        (r.kind, r.name.as_str(), r.full.as_str()),
        (RefKind::Tag, "v1.0", "refs/tags/v1.0")
    );
}

#[test]
fn leading_newline_between_records_is_ignored() {
    assert_eq!(
        parse_ref(&format!("\n{}", rec("refs/heads/m", "", "", "")))
            .unwrap()
            .name,
        "m"
    );
}

#[test]
fn unknown_namespaces_and_short_records_are_skipped() {
    assert!(parse_ref(&rec("refs/stash", "", "", "")).is_none());
    assert!(parse_ref("refs/heads/x\x1fabc").is_none());
}
