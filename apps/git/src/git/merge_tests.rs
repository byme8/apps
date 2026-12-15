use super::*;

fn out(tokens: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for t in tokens {
        bytes.extend_from_slice(t.as_bytes());
        bytes.push(0);
    }
    bytes
}

const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

fn stage(n: u8, id: &str, path: &str) -> String {
    format!("100644 {id} {n}\t{path}")
}

#[test]
fn clean_merge_has_no_conflicts() {
    assert!(parse(&out(&[TREE, ""])).conflicts.is_empty());
}

#[test]
fn informational_message_is_not_a_conflict() {
    let bytes = out(&[
        TREE,
        "",
        "1",
        "f.txt",
        "Auto-merging",
        "Auto-merging f.txt\n",
    ]);
    assert!(parse(&bytes).conflicts.is_empty());
}

#[test]
fn content_conflict_carries_stage_blobs_and_message() {
    let (s1, s2, s3) = (
        stage(1, "aaa", "a b.txt"),
        stage(2, "bbb", "a b.txt"),
        stage(3, "ccc", "a b.txt"),
    );
    let bytes = out(&[
        TREE,
        &s1,
        &s2,
        &s3,
        "",
        "1",
        "a b.txt",
        "CONFLICT (content)",
        "Merge conflict in a b.txt\n",
    ]);
    let c = &parse(&bytes).conflicts;
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].path, "a b.txt");
    assert_eq!(c[0].kind, "content");
    assert_eq!(c[0].message, "Merge conflict in a b.txt");
    let id = |b: &Option<BlobRef>| b.as_ref().map(|b| (b.mode.clone(), b.id.clone()));
    assert_eq!(id(&c[0].base), Some(("100644".into(), "aaa".into())));
    assert_eq!(id(&c[0].ours), Some(("100644".into(), "bbb".into())));
    assert_eq!(id(&c[0].theirs), Some(("100644".into(), "ccc".into())));
}

#[test]
fn modify_delete_has_only_two_stages() {
    let (s1, s2) = (stage(1, "aaa", "g.txt"), stage(2, "bbb", "g.txt"));
    let bytes = out(&[
        TREE,
        &s1,
        &s2,
        "",
        "1",
        "g.txt",
        "CONFLICT (modify/delete)",
        "g.txt deleted in B\n",
    ]);
    let c = &parse(&bytes).conflicts[0];
    assert_eq!(c.kind, "modify/delete");
    assert!(c.base.is_some() && c.ours.is_some() && c.theirs.is_none());
}

#[test]
fn rename_rename_is_known_only_from_messages() {
    let bytes = out(&[
        TREE,
        "",
        "3",
        "old.txt",
        "one.txt",
        "two.txt",
        "CONFLICT (rename/rename)",
        "Rename old.txt->one.txt in A, old.txt->two.txt in B\n",
    ]);
    let c = parse(&bytes).conflicts;
    assert_eq!(
        c.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["old.txt", "one.txt", "two.txt"]
    );
    assert!(
        c.iter()
            .all(|c| c.kind == "rename/rename" && c.base.is_none() && c.ours.is_none())
    );
}

#[test]
fn unusual_paths_survive() {
    let paths = ["dir/é ü 日本.txt", "we\nird.txt"];
    let mut tokens = vec![TREE.to_string()];
    tokens.extend(paths.iter().map(|p| stage(2, "bbb", p)));
    tokens.extend(["".into(), "2".into(), paths[0].into(), paths[1].into()]);
    tokens.extend(["CONFLICT (add/add)".into(), "msg\n".into()]);
    let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
    let c = parse(&out(&refs)).conflicts;
    assert_eq!(c.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), paths);
    assert!(c.iter().all(|c| c.kind == "add/add" && c.ours.is_some()));
}

#[test]
fn truncated_messages_do_not_panic() {
    let bytes = out(&[TREE, "", "5", "a.txt"]);
    assert!(parse(&bytes).conflicts.is_empty());
}
