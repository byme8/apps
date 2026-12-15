use gpui::{ClickEvent, Context, Div, Stateful, div, prelude::*, px};
use ui_kit_gpui::dialog::{self, actions, checkbox, confirm_panel, item_list, subtitle, warning};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, primary_button};

use super::dialogs::{BODY_GAP, Dialog};
use super::format;
use super::history_restore::Restore;
use super::shell::Shell;
use crate::git::history_restore::{Plan, Target};

fn title(restore: &Restore, plan: &Plan) -> String {
    let when = &restore.when;
    match &restore.target {
        Target::File { path, .. } => format!("Restore {path} to {when}?"),
        _ => {
            let shown = if plan.is_empty() { &restore.plan } else { plan };
            format!("Restore {} to {when}?", format::files(shown.len()))
        }
    }
}

fn verb(n: usize, what: &str) -> String {
    let are = if n == 1 { "is" } else { "are" };
    format!("{} {are} {what}", format::files(n))
}

fn summary(restore: &Restore, plan: &Plan) -> String {
    let all_lost = plan.expected.keys().all(|p| restore.plan.lost.contains(p));
    let any_lost = !plan.lost.is_empty();
    let mut text = String::new();
    let one = matches!(restore.target, Target::File { .. });
    if one && !restore.plan.deletes.is_empty() {
        text += "This deletes the file. ";
    } else if !one && !plan.is_empty() {
        let counts = [
            (plan.writes.len(), "written"),
            (plan.deletes.len(), "deleted"),
        ];
        let parts: Vec<String> = counts
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| verb(n, what))
            .collect();
        text += &format!("{}. ", parts.join(" and "));
    }
    let kept = match (one, any_lost) {
        _ if plan.is_empty() || all_lost => "",
        (true, _) => "Its current content stays in the history. ",
        (false, false) => "Their current content stays in the history. ",
        (false, true) => "Except for the files below, their current content stays in the history. ",
    };
    text += kept;
    match restore.plan.skipped.len() {
        0 => {}
        1 => text += "1 file is skipped, because its content was not kept.",
        n => text += &format!("{n} files are skipped, because their contents were not kept."),
    }
    text.trim_end().to_string()
}

impl Shell {
    pub(super) fn restore_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(Dialog::Restore(restore)) = &self.ops.dialog else {
            return confirm_panel("restore-dialog", "");
        };
        let plan = restore.chosen();
        let lost: Vec<String> = restore.plan.lost.iter().cloned().collect();
        let one = matches!(restore.target, Target::File { .. });
        let text = summary(restore, &plan);
        let deletes = plan.deletes.iter().filter(|_| !one);
        let deletes: Vec<_> = deletes
            .map(|p| (p.clone(), "deleted".to_string()))
            .collect();
        let lead = match lost.len() {
            1 => "The current content of this file was not kept:",
            _ => "The current content of these files was not kept:",
        };
        let tick = match (one, lost.len()) {
            (true, _) => "Restore it anyway; this cannot be undone",
            (_, 1) => "Restore it too; this cannot be undone",
            _ => "Restore them too; this cannot be undone",
        };
        let content = div()
            .flex()
            .flex_col()
            .when(!text.is_empty(), |d| d.child(subtitle(text)))
            .when(!deletes.is_empty(), |d| {
                d.child(item_list("restore-deletes", deletes))
            })
            .when(!lost.is_empty(), |d| {
                d.child(div().mt(px(BODY_GAP)).child(warning(lead, lost)))
                    .child(checkbox("restore-lost", tick, restore.lose).on_click(
                        cx.listener(|s, _: &ClickEvent, _, cx| s.toggle_restore_lost(cx)),
                    ))
            });
        let p = palette();
        let (name, fill) = match restore.lose {
            true => ("Restore without undo", p.danger),
            false => ("Restore", p.accent),
        };
        let enabled = !self.busy() && !plan.is_empty();
        let cancel = button("dialog-cancel", "Cancel", true)
            .when_some(self.cancel_focus(), |b, h| b.track_focus(&h))
            .on_click(cx.listener(|s, _: &ClickEvent, window, cx| {
                s.close_overlay(window, cx);
            }));
        let confirm = primary_button("restore", name, fill, enabled)
            .on_click(cx.listener(|s, _: &ClickEvent, window, cx| s.restore(window, cx)));
        confirm_panel("restore-dialog", title(restore, &plan))
            .child(dialog::body(
                "restore-body",
                &self.chrome.dialog.scroll,
                content,
            ))
            .child(actions().child(cancel).child(confirm))
    }
}
