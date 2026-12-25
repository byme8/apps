use gpui::TestAppContext;
use serde_json::json;

use crate::e2e::app::launch;
use crate::e2e::fixture::{Folder, saved};
use crate::server::event::Usage;
use crate::ui::shell::Shell;

const NOWHERE: &str = "/harness-test-no-such-folder";
const MISSING: &str =
    "Could not start the terminal: the folder /harness-test-no-such-folder is missing";
const TOGGLE: &str = "icon button \"U+EAE8\"";

fn failure(app: &mut crate::e2e::app::App) -> Option<String> {
    app.shell(|shell| shell.terminal_failure().map(str::to_string))
}

#[gpui::test]
fn the_terminal_button_and_key_ask_for_a_shell_in_the_threads_folder(cx: &mut TestAppContext) {
    // TEST_POINT: both ways lead to the terminal, and a missing folder is told instead of a shell
    let mut start = saved(1, &[1]);
    start.threads[0].folder = NOWHERE.into();
    let folder = Folder::new(&start);

    let mut app = launch(cx, &folder);
    app.click(TOGGLE);
    assert_eq!(
        failure(&mut app).as_deref(),
        Some(MISSING),
        "{}",
        app.shown()
    );
    drop(app);

    let mut app = launch(cx, &folder);
    app.press("ctrl-`");
    assert_eq!(failure(&mut app).as_deref(), Some(MISSING));
}

#[gpui::test]
fn the_details_card_has_the_context_the_agent_reports(cx: &mut TestAppContext) {
    // TEST_POINT: the user sees how full the context is
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");

    app.update(
        1,
        json!({ "event": "usage", "data": { "used": 24_000, "size": 200_000 } }),
    );

    assert!(
        app.shows("pressable \"Open the folder\""),
        "{}",
        app.shown()
    );
    let shown = app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        shell.read(cx).details_usage(cx)
    });
    let usage = Usage {
        used: 24_000,
        size: 200_000,
    };
    assert_eq!(shown, Some(usage));
}
