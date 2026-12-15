use gpui::TestAppContext;

use super::fixture::{Folder, build, desktop, snapshot};
use super::launch;
use crate::groups::Field;

// TEST_POINT: a pinned group is the reason this app exists; it must be creatable from the keyboard, follow a build as processes come and go, keep a nested compiler under its cargo across a non-matching process, and survive a restart.
#[gpui::test]
fn watch_my_rust_build(cx: &mut TestAppContext) {
    let folder = Folder::new("build");
    let mut app = launch(cx, &folder, snapshot(desktop()));

    app.press("ctrl-n");
    app.type_text("Rust compilers");
    app.press("tab tab");
    app.type_text(r"^(cargo|rustc)\.exe$");
    app.click("group-confirm");
    assert!(
        app.bounds("group-confirm").is_none(),
        "the dialog stayed open"
    );
    assert_eq!(
        app.section("Rust compilers"),
        ["Rust compilers: 0 processes", "No matching processes."]
    );

    app.push(snapshot(build()));
    assert_eq!(
        app.section("Rust compilers"),
        [
            "Rust compilers: 3 processes",
            "cargo.exe 500",
            "  rustc.exe 520",
            "  rustc.exe 530"
        ]
    );

    app.push(snapshot(desktop()));
    assert_eq!(
        app.section("Rust compilers"),
        ["Rust compilers: 0 processes", "No matching processes."]
    );

    let mut app = app.restart(cx, &folder, snapshot(desktop()));
    assert_eq!(app.groups(), ["Rust compilers"]);
    assert_eq!(
        app.section("Rust compilers"),
        ["Rust compilers: 0 processes", "No matching processes."]
    );
}

// TEST_POINT: pinning from the row menu is the quick path to a group; switching the match to the command line must tell two processes with the same image name apart.
#[gpui::test]
fn pin_a_process_from_the_list(cx: &mut TestAppContext) {
    let folder = Folder::new("pin");
    let mut app = launch(cx, &folder, snapshot(desktop()));

    app.right_click("row all 300");
    app.click("menu Pin as group...");
    let (name, pattern) = app.read(|s, cx| {
        let d = s.dialog.as_ref().expect("Pin as group opened no dialog");
        (
            d.name.read(cx).text().to_owned(),
            d.pattern.read(cx).text().to_owned(),
        )
    });
    assert_eq!((name.as_str(), pattern.as_str()), ("node", r"^node\.exe$"));

    app.click("match-command_line");
    app.press(if cfg!(target_os = "macos") {
        "tab cmd-a"
    } else {
        "tab ctrl-a"
    });
    app.type_text("vite");
    app.click("group-confirm");

    let def = app.shell(|s| s.model.groups[0].def.clone());
    assert_eq!(
        (def.field, def.pattern.as_str()),
        (Field::CommandLine, "vite")
    );
    assert_eq!(app.section("node"), ["node: 1 process", "node.exe 300"]);
}

// TEST_POINT: renaming, reordering and deleting groups are each saved separately; a restart is the only proof that all three reached the settings file.
#[gpui::test]
fn tidy_my_groups(cx: &mut TestAppContext) {
    let groups = [
        ("Browsers", r"^chrome\.exe$"),
        ("Editors", r"^code\.exe$"),
        ("Node", r"^node\.exe$"),
    ];
    let folder = Folder::with_groups("tidy", &groups);
    let mut app = launch(cx, &folder, snapshot(desktop()));
    assert_eq!(app.groups(), ["Browsers", "Editors", "Node"]);

    let editors = app.group("Editors");
    app.click(&editors);
    app.press(if cfg!(target_os = "macos") {
        "f2 cmd-a"
    } else {
        "f2 ctrl-a"
    });
    app.type_text("Code editors");
    app.press("enter");
    assert_eq!(app.groups(), ["Browsers", "Code editors", "Node"]);

    app.press("alt-up");
    assert_eq!(app.groups(), ["Code editors", "Browsers", "Node"]);

    let node = app.group("Node");
    app.click(&node);
    app.press("ctrl-delete");
    assert_eq!(app.groups().len(), 3, "Ctrl+Del deleted without asking");
    app.click("delete-confirm");
    assert_eq!(app.groups(), ["Code editors", "Browsers"]);

    let mut app = app.restart(cx, &folder, snapshot(desktop()));
    assert_eq!(app.groups(), ["Code editors", "Browsers"]);
    assert_eq!(
        app.section("Code editors"),
        [
            "Code editors: 2 processes",
            "code.exe 200",
            "  code.exe 210"
        ]
    );
}
