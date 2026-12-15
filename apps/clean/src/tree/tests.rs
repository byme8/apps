use super::*;

fn file(name: &str, size: u64) -> ScanNode {
    ScanNode {
        name: name.into(),
        is_dir: false,
        size,
        files: 1,
        dirs: 0,
        modified: None,
        error: false,
        children: vec![],
    }
}

fn dir(name: &str, children: Vec<ScanNode>) -> ScanNode {
    let mut d = ScanNode {
        name: name.into(),
        is_dir: true,
        size: 0,
        files: 0,
        dirs: 0,
        modified: None,
        error: false,
        children,
    };
    d.recompute_totals();
    d
}

fn sample() -> Tree {
    let root = dir(
        "root",
        vec![
            file("small.txt", 10),
            dir(
                "a",
                vec![file("big.bin", 1000), dir("b", vec![file("x", 5)])],
            ),
            file("mid.txt", 100),
        ],
    );
    Tree::from_scan(PathBuf::from("/root"), root)
}

#[test]
fn totals_and_sorting() {
    let t = sample();
    let root = t.get(t.root);
    assert_eq!(root.size, 1115);
    assert_eq!(root.files, 4);
    assert_eq!(root.dirs, 2);
    let names: Vec<_> = root
        .children
        .iter()
        .map(|&c| t.get(c).name.as_str())
        .collect();
    assert_eq!(names, ["a", "mid.txt", "small.txt"]);
}

#[test]
fn paths_and_find() {
    let t = sample();
    let b = t.find(Path::new("/root/a/b")).unwrap();
    assert_eq!(t.get(b).name, "b");
    assert_eq!(t.path(b), PathBuf::from("/root/a/b"));
    assert_eq!(t.ancestry(b).len(), 3);
}

#[test]
fn remove_updates_ancestors_in_memory_only() {
    let mut t = sample();
    let big = t.find(Path::new("/root/a/big.bin")).unwrap();
    assert!(t.remove(big));
    assert!(!t.is_alive(big));
    assert_eq!(t.get(t.root).size, 115);
    assert_eq!(t.get(t.root).files, 3);
    let names: Vec<_> = t
        .get(t.root)
        .children
        .iter()
        .map(|&c| t.get(c).name.as_str())
        .collect();
    assert_eq!(names, ["mid.txt", "small.txt", "a"]);

    let a = t.find(Path::new("/root/a")).unwrap();
    let b = t.find(Path::new("/root/a/b")).unwrap();
    assert!(t.remove(a));
    assert!(!t.is_alive(b));
    assert_eq!(t.get(t.root).dirs, 0);
    assert_eq!(t.get(t.root).size, 110);
    assert!(!t.remove(t.root));
}

#[test]
fn graft_replaces_subtree() {
    let mut t = sample();
    let a = t.find(Path::new("/root/a")).unwrap();
    t.graft(a, dir("a", vec![file("new", 7)]));
    assert_eq!(t.get(a).size, 7);
    assert_eq!(t.get(t.root).size, 117);
    assert_eq!(t.get(t.root).dirs, 1);
    assert!(t.find(Path::new("/root/a/big.bin")).is_none());
}
