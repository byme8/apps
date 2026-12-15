use gpui::TestAppContext;

use super::fixture::{Folder, desktop, set_cpu, snapshot};
use super::launch;
use crate::perf::DeviceKey;

fn busy_node() -> Vec<crate::sample::Process> {
    let mut all = desktop();
    set_cpu(&mut all, 300, 0.5);
    set_cpu(&mut all, 310, 0.2);
    all
}

// TEST_POINT: the CPU chart is where a person sees which application is loading the machine; right-clicking its band must offer to end that whole application, list every one of its processes, and end exactly those.
#[gpui::test]
fn end_the_busiest_app_from_the_cpu_chart(cx: &mut TestAppContext) {
    let folder = Folder::new("cpu-chart");
    let mut app = launch(cx, &folder, snapshot(busy_node()));
    app.push(snapshot(busy_node()));
    app.press("ctrl-2");
    assert_eq!(app.shell(|s| s.perf.selected), DeviceKey::Cpu);
    let first = app.shell(|s| s.perf.cpu_apps.bands.first().cloned());
    assert_eq!(first.as_deref(), Some("node.exe"));

    app.right_click_inside("apps-chart", 0.999, 0.6);
    app.click("menu End task...");
    let (title, items) = app.end_dialog().expect("End task opened no dialog");
    assert_eq!(title, "End 2 processes?");
    assert_eq!(items, ["node.exe 300", "node.exe 310"]);

    app.click("end-confirm");
    let mut ended = app.effects.ended();
    ended.sort_unstable();
    assert_eq!(ended, [300, 310]);
}

// TEST_POINT: the Memory pane has only the per-application chart, and its legend rows carry the same menu; a one-process application must get the single-process confirmation, not "End 1 processes?".
#[gpui::test]
fn end_one_app_from_the_memory_legend(cx: &mut TestAppContext) {
    let folder = Folder::new("memory-legend");
    let mut app = launch(cx, &folder, snapshot(desktop()));
    app.press("ctrl-2");
    app.press("down");
    assert_eq!(app.shell(|s| s.perf.selected), DeviceKey::Memory);
    assert!(
        app.bounds("apps-chart").is_some(),
        "no per-application chart"
    );

    app.right_click("legend chrome.exe");
    app.click("menu End task...");
    let (title, items) = app.end_dialog().expect("End task opened no dialog");
    assert_eq!(title, "End chrome.exe?");
    assert_eq!(items, ["chrome.exe 400"]);
}
