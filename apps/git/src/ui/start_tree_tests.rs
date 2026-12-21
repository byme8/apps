use std::collections::HashSet;
use std::path::PathBuf;

use super::start_tree::{Row, SEP, rows};
use crate::recent::Recent;

fn recent(path: &str, opened: u64) -> Recent {
    Recent {
        path: PathBuf::from(path),
        opened,
        active: None,
    }
}

fn root() -> &'static str {
    if cfg!(windows) { "C:\\" } else { "/" }
}

fn p(rel: &str) -> String {
    format!("{}{}", root(), rel.replace('/', SEP))
}

fn folders(rows: &[Row]) -> Vec<(String, usize)> {
    rows.iter()
        .filter_map(|r| match r {
            Row::Folder { label, depth, .. } => Some((label.clone(), *depth)),
            Row::Leaf { .. } => None,
        })
        .collect()
}

fn leaves(rows: &[Row]) -> Vec<usize> {
    rows.iter()
        .filter_map(|r| match r {
            Row::Leaf { index, .. } => Some(*index),
            Row::Folder { .. } => None,
        })
        .collect()
}

fn first_key(rows: &[Row]) -> String {
    match &rows[0] {
        Row::Folder { key, .. } => key.clone(),
        Row::Leaf { .. } => panic!("expected a folder first"),
    }
}

#[test]
fn single_child_chains_compress_into_one_row() {
    // TEST_POINT: a long path to one repository must show as one folder row, not a staircase.
    let list = [recent(&p("work/clients/acme/app"), 1)];
    let out = rows(&list, None, "", &HashSet::new());
    assert_eq!(out.len(), 2);
    let want = ["work", "clients", "acme"].join(SEP);
    assert_eq!(folders(&out).len(), 1);
    assert_eq!(folders(&out)[0].1, 0);
    let Row::Folder { label, .. } = &out[0] else {
        panic!()
    };
    assert!(label.ends_with(&want), "{label}");
    assert!(matches!(
        out[1],
        Row::Leaf {
            index: 0,
            depth: 1,
            ..
        }
    ));
}

#[test]
fn paths_under_home_are_labelled_with_a_tilde() {
    // TEST_POINT: the user's home folder must read as "~", not as its full path.
    let home = PathBuf::from(p("people/ann"));
    let list = [
        recent(&p("people/ann/code/one"), 2),
        recent(&p("people/ann/code/two"), 1),
    ];
    let out = rows(&list, Some(home.as_path()), "", &HashSet::new());
    let Row::Folder { label, shown, .. } = &out[0] else {
        panic!()
    };
    assert_eq!(label, &format!("~{SEP}code"));
    assert_eq!(shown, label);
    assert_eq!(leaves(&out), vec![0, 1]);
}

#[test]
fn siblings_keep_the_recency_order_of_the_input() {
    // TEST_POINT: the most recently opened repository and folder come first, not alphabetical order.
    let list = [
        recent(&p("zeta/a/repo1"), 9),
        recent(&p("alpha/b/repo2"), 5),
        recent(&p("zeta/a/repo3"), 1),
    ];
    let out = rows(&list, None, "", &HashSet::new());
    let tops: Vec<String> = out
        .iter()
        .filter_map(|r| match r {
            Row::Folder {
                label, depth: 0, ..
            } => Some(label.clone()),
            _ => None,
        })
        .collect();
    assert!(
        tops[0].contains("zeta") && tops[1].contains("alpha"),
        "{tops:?}"
    );
    assert_eq!(leaves(&out), vec![0, 2, 1]);
}

#[test]
fn query_hides_non_matching_leaves_and_keeps_parents_open() {
    // TEST_POINT: searching must show the path to each match even when the folder was closed.
    let list = [
        recent(&p("code/shared/alpha"), 3),
        recent(&p("code/shared/beta"), 2),
        recent(&p("code/other/gamma"), 1),
    ];
    let all = rows(&list, None, "", &HashSet::new());
    let closed: HashSet<String> = all
        .iter()
        .filter_map(|r| match r {
            Row::Folder { key, .. } => Some(key.clone()),
            _ => None,
        })
        .collect();
    assert!(leaves(&rows(&list, None, "", &closed)).is_empty());
    let found = rows(&list, None, " BETA ", &closed);
    assert_eq!(leaves(&found), vec![1]);
    assert!(
        found
            .iter()
            .all(|r| !matches!(r, Row::Folder { open: false, .. }))
    );
    assert!(leaves(&rows(&list, None, "nomatch", &closed)).is_empty());
}

#[test]
fn closed_key_survives_adding_a_repository_under_a_compressed_chain() {
    // TEST_POINT: a folder the user collapsed must stay collapsed when a second repository appears beside the first.
    let one = [recent(&p("code/clients/app"), 2)];
    let key = first_key(&rows(&one, None, "", &HashSet::new()));
    let two = [
        recent(&p("code/clients/app"), 2),
        recent(&p("code/clients/lib"), 3),
    ];
    let closed: HashSet<String> = HashSet::from([key.clone()]);
    let out = rows(&two, None, "", &closed);
    assert_eq!(first_key(&out), key);
    assert!(matches!(out[0], Row::Folder { open: false, .. }));
    assert_eq!(out.len(), 1);
}

#[test]
fn leaf_parent_is_the_key_of_its_folder() {
    // TEST_POINT: keyboard navigation uses the parent key to collapse and to jump to the folder.
    let list = [recent(&p("code/app"), 1)];
    let out = rows(&list, None, "", &HashSet::new());
    let key = first_key(&out);
    assert_eq!(out[1].parent(), Some(key.as_str()));
    assert_eq!(out[0].parent(), None);
    assert_eq!(out[1].depth(), 1);
}

#[cfg(windows)]
#[test]
fn windows_folds_case_when_merging_folders() {
    // TEST_POINT: C:\Code and c:\code are one folder on Windows.
    let list = [recent("C:\\Code\\a\\one", 2), recent("c:\\code\\b\\two", 1)];
    let out = rows(&list, None, "", &HashSet::new());
    assert_eq!(
        out.iter()
            .filter(|r| matches!(r, Row::Folder { depth: 0, .. }))
            .count(),
        1
    );
}

#[cfg(windows)]
#[test]
fn windows_unc_root_is_one_node() {
    // TEST_POINT: \\server\share must not split into a "\\" folder plus a server folder.
    let list = [
        recent("\\\\srv\\share\\code\\one", 2),
        recent("\\\\srv\\share\\code\\two", 1),
    ];
    let out = rows(&list, None, "", &HashSet::new());
    let Row::Folder {
        label, depth: 0, ..
    } = &out[0]
    else {
        panic!()
    };
    assert!(label.starts_with("\\\\srv\\share"), "{label}");
    assert_eq!(leaves(&out), vec![0, 1]);
}
