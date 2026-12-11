use gpui::{Entity, TestAppContext};

use super::changes::{active_pane, dirty, key, to_changes};
use super::{App, launch};
use crate::harness::ThreadState;
use crate::harness::fake::{self, NAME};
use crate::ui::changes::Group;
use crate::ui::compare::FileDiffPane;
use crate::ui::dialogs::Dialog;
use crate::ui::keys::chord;

fn open_dialog(app: &mut App) -> bool {
    app.read(|s, _| matches!(s.ops.dialog, Some(Dialog::Agent(_))))
}

fn shown_groups(app: &mut App) -> Vec<(String, Vec<String>)> {
    app.read(|s, _| {
        let Some(Dialog::Agent(a)) = &s.ops.dialog else {
            return Vec::new();
        };
        let Some(Ok(groups)) = &a.lists[0].groups else {
            return Vec::new();
        };
        groups
            .iter()
            .map(|g| {
                let ids = g.threads.iter().map(|t| t.id.clone()).collect();
                (g.project.clone(), ids)
            })
            .collect()
    })
}

fn config_diff(app: &mut App) -> Entity<FileDiffPane> {
    to_changes(app);
    app.act(|s, _, cx| s.select_change(key(Group::Changes, "config.json"), cx));
    app.wait("the diff pane", |s| active_pane(s).is_some());
    let pane = app.read(|s, _| active_pane(s).unwrap());
    for _ in 0..400 {
        app.settle();
        if app.read(|_, cx| pane.read(cx).probe_ready()) {
            return pane;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the diff did not load");
}

#[gpui::test]
fn ctrl_k_sends_the_selected_lines_and_a_comment_to_the_chosen_thread(cx: &mut TestAppContext) {
    let repo = dirty("ask_agent_sends");
    let mut app = launch(cx, &repo);
    let pane = config_diff(&mut app);

    app.press(chord!("k"));
    assert!(!open_dialog(&mut app), "nothing is selected yet");

    app.act(|_, _, cx| pane.update(cx, |p, cx| p.probe_select_new_side(cx)));
    app.press(chord!("k"));
    assert!(open_dialog(&mut app));
    app.wait(
        "the threads to load",
        |s| matches!(&s.ops.dialog, Some(Dialog::Agent(a)) if a.lists[0].groups.is_some()),
    );

    assert_eq!(
        shown_groups(&mut app),
        vec![
            ("Git".to_string(), vec!["git-busy".to_string()]),
            (
                "Core".to_string(),
                vec!["core-new".to_string(), "core-old".to_string()]
            ),
        ]
    );

    let core = fake::thread("Core", "core-new", 200, ThreadState::Waiting);
    app.act(|s, w, cx| s.send_to_agent(core.clone(), w, cx));
    assert!(open_dialog(&mut app), "an empty comment is not sent");
    assert!(fake::take_sent().is_empty());

    app.type_text("Use a constant here.");
    app.act(|s, w, cx| s.send_to_agent(core.clone(), w, cx));
    app.wait("the dialog to close", |s| s.ops.dialog.is_none());

    let sent = fake::take_sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].thread, "core-new");
    assert_eq!(
        sent[0].message,
        "In `config.json`, line 1:\n\n```json\n{\"mode\": \"unstaged\"}\n```\n\nUse a constant here.\n"
    );
    let note = app.read(|s, _| s.ops.note.clone());
    assert_eq!(
        note,
        Some((
            format!("Sent to \u{201c}Thread core-new\u{201d} in {NAME}."),
            false
        ))
    );
    let selected = app.read(|_, cx| pane.read(cx).snippet(cx).is_some());
    assert!(!selected, "a sent citation clears the selection");
}

#[gpui::test]
fn escape_in_the_comment_closes_the_dialog_without_sending(cx: &mut TestAppContext) {
    let repo = dirty("ask_agent_escape");
    let mut app = launch(cx, &repo);
    let pane = config_diff(&mut app);
    app.act(|_, _, cx| pane.update(cx, |p, cx| p.probe_select_new_side(cx)));
    app.press(chord!("k"));
    assert!(open_dialog(&mut app));
    app.type_text("Never mind");
    app.press("escape");
    assert!(!open_dialog(&mut app));
    assert!(fake::take_sent().is_empty());
}
