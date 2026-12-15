use super::*;

fn item(name: &str, target: Target) -> Item {
    Item {
        name: name.into(),
        target,
    }
}

// TEST_POINT: a NoBS item stays when a same-named Windows entry follows, and Windows duplicates are dropped
#[test]
fn nobs_item_survives_dedupe() {
    let nobs = item(
        "Task Manager",
        Target::NobsApp {
            dir: "d".into(),
            exe: None,
        },
    );
    let mut items = vec![nobs.clone()];
    let mut seen = HashSet::new();
    let lnk = |p: &str| item("Task Manager", Target::App { path: p.into() });
    push_unique(&mut items, &mut seen, lnk("a.lnk"));
    push_unique(&mut items, &mut seen, lnk("b.lnk"));
    assert_eq!(items.len(), 2);
    assert_eq!(items[0], nobs);
    assert_eq!(
        items[1].target,
        Target::App {
            path: "a.lnk".into()
        }
    );
}

// TEST_POINT: dedupe ignores letter case
#[test]
fn dedupe_is_case_insensitive() {
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    push_unique(
        &mut items,
        &mut seen,
        item("Notepad", Target::App { path: "a".into() }),
    );
    push_unique(
        &mut items,
        &mut seen,
        item("NOTEPAD", Target::StoreApp { aumid: "b".into() }),
    );
    assert_eq!(items.len(), 1);
}
