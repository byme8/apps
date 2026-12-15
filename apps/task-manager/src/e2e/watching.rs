use gpui::TestAppContext;

use super::fixture::{Folder, desktop, process, set_cpu, snapshot};
use super::launch;
use crate::perf::DeviceKey;
use crate::tree::{Column, Sort};

const DESKTOP_TREE: [&str; 9] = [
    "All processes: 8 processes",
    "explorer.exe 100",
    "  chrome.exe 400",
    "  code.exe 200",
    "    code.exe 210",
    "    node.exe 300",
    "    node.exe 310",
    "MsMpEng.exe 150",
    "System 4",
];

// TEST_POINT: the first thing anyone does is look at the tree and sort by CPU to find what is busy; if parents lose their children or a new sample does not reorder, the app shows a stale or wrong picture.
#[gpui::test]
fn see_whats_running(cx: &mut TestAppContext) {
    let folder = Folder::new("see");
    let mut app = launch(cx, &folder, snapshot(desktop()));
    assert_eq!(app.section("All processes"), DESKTOP_TREE);

    app.click("sort cpu");
    assert_eq!(app.shell(|s| s.model.sort), Sort::by(Column::Cpu));
    let busiest = app.section("All processes");
    assert_eq!(busiest[1], "MsMpEng.exe 150");
    assert_eq!(busiest[2..4], ["explorer.exe 100", "  chrome.exe 400"]);

    let mut next = desktop();
    set_cpu(&mut next, 150, 0.01);
    set_cpu(&mut next, 100, 0.40);
    app.push(snapshot(next));
    let rows = app.section("All processes");
    assert_eq!(rows[1], "explorer.exe 100");
    let cpu = |app: &mut super::App, pid: u32| {
        app.shell(|s| s.model.tree.nodes.iter().find(|p| p.id.pid == pid)?.cpu)
    };
    assert_eq!(cpu(&mut app, 100), Some(0.40));
    assert_eq!(cpu(&mut app, 150), Some(0.01));
}

// TEST_POINT: filtering is how a person finds one process among hundreds; the ancestors must stay so the match keeps its place in the tree, the counts must say how much is hidden, and Escape must bring everything back.
#[gpui::test]
fn find_a_process(cx: &mut TestAppContext) {
    let folder = Folder::new("find");
    let mut app = launch(cx, &folder, snapshot(desktop()));

    app.press("ctrl-f");
    app.type_text("chrom");
    assert_eq!(
        app.section("All processes"),
        [
            "All processes: 1 of 8 processes",
            "explorer.exe 100",
            "  chrome.exe 400"
        ]
    );
    assert_eq!(app.status(), "Showing 1 of 8 processes.");

    app.press("escape");
    assert_eq!(app.section("All processes"), DESKTOP_TREE);
    assert_eq!(app.status(), "");
}

// TEST_POINT: pausing exists so rows stop moving while a person reads them; a sample that slips through while paused, or F5 doing nothing, makes the pause useless.
#[gpui::test]
fn pause_to_read(cx: &mut TestAppContext) {
    let folder = Folder::new("pause");
    let mut app = launch(cx, &folder, snapshot(desktop()));

    app.press("ctrl-p");
    assert_eq!(app.status(), "Paused. Press Ctrl+P to resume.");
    let mut with_notepad = desktop();
    with_notepad.push(process(600, Some(100), "notepad.exe"));
    app.push(snapshot(with_notepad));
    assert_eq!(app.section("All processes"), DESKTOP_TREE);

    app.press("f5");
    let refreshed = app.section("All processes");
    assert_eq!(refreshed[0], "All processes: 9 processes");
    assert!(refreshed.contains(&"  notepad.exe 600".to_owned()));

    let with_calc = || {
        let mut all = desktop();
        all.push(process(610, Some(100), "calc.exe"));
        snapshot(all)
    };
    app.push(with_calc());
    assert_eq!(app.section("All processes"), refreshed);

    app.press("ctrl-p");
    assert_eq!(app.status(), "");
    assert_eq!(app.section("All processes"), refreshed);
    app.push(with_calc());
    let resumed = app.section("All processes");
    assert!(resumed.contains(&"  calc.exe 610".to_owned()));
    assert!(!resumed.contains(&"  notepad.exe 600".to_owned()));
}

// TEST_POINT: when the machine feels slow a person needs to see whether CPU or memory is the cause and then get straight back to the process they were inspecting; if Performance shows an empty graph or Ctrl+1 loses their place, they cannot tell what is loading the machine.
#[gpui::test]
fn check_machine_load(cx: &mut TestAppContext) {
    let folder = Folder::new("load");
    let mut app = launch(cx, &folder, snapshot(desktop()));
    for cpu in [0.2, 0.6] {
        let mut next = desktop();
        set_cpu(&mut next, 400, cpu);
        app.push(snapshot(next));
    }
    app.click("row all 400");
    assert_eq!(app.cursor().as_deref(), Some("  chrome.exe 400"));

    app.press("ctrl-2");
    assert!(app.bounds("sort cpu").is_none(), "the table is still shown");
    assert_eq!(app.shell(|s| s.perf.selected), DeviceKey::Cpu);
    let points = app.shell(|s| s.perf.series(DeviceKey::Cpu, 0).len());
    assert_eq!(points, 3);

    app.press("down");
    assert_eq!(app.shell(|s| s.perf.selected), DeviceKey::Memory);

    app.press("ctrl-1");
    assert!(app.bounds("sort cpu").is_some(), "the table is not shown");
    assert_eq!(app.cursor().as_deref(), Some("  chrome.exe 400"));
}
