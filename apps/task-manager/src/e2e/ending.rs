use std::collections::HashMap;

use gpui::{Modifiers, TestAppContext};

use super::fixture::{Folder, build, desktop, snapshot};
use super::launch;

fn assert_children_first(ended: &[u32]) {
    let parent: HashMap<u32, u32> = build()
        .iter()
        .filter_map(|p| Some((p.id.pid, p.parent?)))
        .collect();
    let at = |pid: u32| ended.iter().position(|&p| p == pid);
    for &child in ended {
        if let Some(up) = parent.get(&child).and_then(|&p| at(p)) {
            assert!(
                at(child) < Some(up),
                "{child} was ended after its parent {}: {ended:?}",
                ended[up]
            );
        }
    }
}

fn sorted(mut pids: Vec<u32>) -> Vec<u32> {
    pids.sort_unstable();
    pids
}

// TEST_POINT: ending a group is the one-key way to stop a runaway build; the dialog must list every member before anything is ended, Enter must not confirm a destructive action, and exactly the listed processes must be ended, children first.
#[gpui::test]
fn kill_a_stuck_build(cx: &mut TestAppContext) {
    let folder = Folder::with_groups("kill", &[("Rust compilers", r"^(cargo|rustc)\.exe$")]);
    let mut app = launch(cx, &folder, snapshot(build()));
    let header = app.group("Rust compilers");
    app.click(&header);

    app.press("delete");
    let members = ["cargo.exe 500", "rustc.exe 520", "rustc.exe 530"];
    let (title, items) = app.end_dialog().expect("Del opened no dialog");
    assert_eq!(title, "End 3 processes in Rust compilers?");
    assert_eq!(items, members);

    app.press("enter");
    assert!(app.end_dialog().is_some(), "Enter closed the dialog");
    assert!(app.effects.ended().is_empty(), "Enter ended processes");

    app.click("end-confirm");
    assert_eq!(app.end_dialog(), None);
    let ended = app.effects.ended();
    assert_eq!(sorted(ended.clone()), [500, 520, 530]);
    assert_children_first(&ended);
    assert_eq!(app.status(), "Ended 3 processes.");
}

// TEST_POINT: End process tree must reach children that no group or filter would show, such as the linker under rustc, and must name them in the dialog before ending them.
#[gpui::test]
fn end_a_whole_process_tree(cx: &mut TestAppContext) {
    let folder = Folder::new("tree");
    let mut app = launch(cx, &folder, snapshot(build()));
    app.click("row all 500");

    app.press("shift-delete");
    let (title, items) = app.end_dialog().expect("Shift+Del opened no dialog");
    assert_eq!(title, "End cargo.exe and its 4 child processes?");
    assert!(items.contains(&"link.exe 540".to_owned()), "{items:?}");
    assert!(items.contains(&"build-script-build.exe 510".to_owned()));
    assert_eq!(items.len(), 5);

    app.click("end-confirm");
    let ended = app.effects.ended();
    assert_eq!(sorted(ended.clone()), [500, 510, 520, 530, 540]);
    assert_children_first(&ended);
    assert_eq!(app.status(), "Ended 5 processes.");
}

// TEST_POINT: a multi-selection built from keys and a Ctrl+click must end exactly the rows the person picked and nothing next to them.
#[gpui::test]
fn end_several_at_once(cx: &mut TestAppContext) {
    let folder = Folder::new("several");
    let mut app = launch(cx, &folder, snapshot(desktop()));
    app.click("row all 100");

    app.press("shift-down shift-down");
    let toggle = if cfg!(target_os = "macos") {
        Modifiers::command()
    } else {
        Modifiers::control()
    };
    app.click_with("row all 310", toggle);
    app.press("delete");
    let (title, items) = app.end_dialog().expect("Del opened no dialog");
    assert_eq!(title, "End 4 processes?");
    assert_eq!(
        items,
        [
            "explorer.exe 100",
            "chrome.exe 400",
            "code.exe 200",
            "node.exe 310"
        ]
    );

    app.click("end-confirm");
    assert_eq!(sorted(app.effects.ended()), [100, 200, 310, 400]);
    assert_eq!(app.status(), "Ended 4 processes.");
}
