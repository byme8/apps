use gpui::TestAppContext;

use super::fixture::Repo;
use super::launch;
use crate::ui::keys::{Down, Up};

#[gpui::test]
fn arrow_keys_move_the_compare_file_selection(cx: &mut TestAppContext) {
    let repo = Repo::new("keys");
    let mut app = launch(cx, &repo);
    app.open_compare("refs/heads/main", "refs/heads/feature/greetings");
    let order: Vec<String> =
        app.compare(|c, _| c.probe_files().into_iter().map(|f| f.path).collect());

    app.cx.dispatch_action(Down);
    app.cx.dispatch_action(Down);
    assert_eq!(
        app.compare(|c, _| c.probe_cursor_path()),
        Some(order[0].clone())
    );
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[0].clone())
    );

    app.cx.dispatch_action(Down);
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[1].clone())
    );

    app.cx.dispatch_action(Up);
    assert_eq!(
        app.compare(|c, _| c.probe_cursor_path()),
        Some(order[0].clone())
    );
    assert_eq!(
        app.compare(|c, _| c.probe_selected()),
        Some(order[0].clone())
    );
}
