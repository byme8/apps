use gpui::{ClickEvent, Context, Div, Stateful, prelude::*};
use ui_kit_gpui::dialog::{actions, confirm_panel, subtitle, warning};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, primary_button};

use super::dialogs::{Dialog, body};
use super::format;
use super::ops_ui::OpAction;
use super::shell::Shell;

impl Shell {
    pub(super) fn message_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let busy = self.busy();
        let initial = self.cancel_focus();
        let cancel = |label: &'static str| {
            button("dialog-cancel", label, true)
                .when_some(initial.clone(), |b, h| b.track_focus(&h))
                .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                    shell.close_overlay(window, cx);
                }))
        };
        match self.ops.dialog.as_ref() {
            Some(Dialog::Confirm {
                title,
                body,
                confirm,
                danger,
                ..
            }) => {
                let fill = if *danger { p.danger } else { p.accent };
                confirm_panel("confirm-dialog", title.clone())
                    .child(subtitle(body.clone()))
                    .child(actions().child(cancel("Cancel")).child(
                        primary_button("dialog-confirm", confirm.clone(), fill, !busy).on_click(
                            cx.listener(|shell, _: &ClickEvent, _, cx| shell.confirm_dialog(cx)),
                        ),
                    ))
            }
            Some(Dialog::Conflict(paths)) => {
                let (title, note) = if paths.is_empty() {
                    (
                        "Nothing to apply",
                        "The change is already on this branch; the cherry-pick is still in progress with nothing to commit. Abort to put the branch back as it was.",
                    )
                } else {
                    (
                        "The cherry-pick stopped with conflicts",
                        "Resolve them in your editor and commit, or abort to put the branch back as it was.",
                    )
                };
                confirm_panel("conflict-dialog", title)
                    .child(subtitle(note))
                    .when(!paths.is_empty(), |panel| {
                        panel.child(body(warning(
                            "These files have conflicts:",
                            paths.iter().cloned(),
                        )))
                    })
                    .child(
                        actions().child(cancel("Close")).child(
                            primary_button("conflict-abort", "Abort cherry-pick", p.danger, !busy)
                                .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                                    shell.ops.dialog = None;
                                    shell.run_op(OpAction::CherryPickAbort, cx);
                                })),
                        ),
                    )
            }
            Some(Dialog::ResetHistory(root)) => {
                let root = root.clone();
                let entry = self.history.of(&root).and_then(|e| e.history.as_ref());
                let steps = format::steps(entry.map_or(0, |h| h.steps.len()));
                let name = root.file_name().unwrap_or(root.as_os_str()).display();
                confirm_panel("reset-history-dialog", "Reset history?")
                    .child(subtitle(format!(
                        "This forgets {steps} for {name}. Your files are not changed."
                    )))
                    .child(actions().child(cancel("Cancel")).child(
                        primary_button("reset-history", "Reset", p.danger, !busy).on_click(
                            cx.listener(move |shell, _: &ClickEvent, window, cx| {
                                shell.reset_history(&root, window, cx)
                            }),
                        ),
                    ))
            }
            Some(Dialog::CloseTab { path, .. }) => {
                confirm_panel("close-tab-dialog", format!("Save changes to {path}?"))
                    .child(subtitle("Your edits are lost if you close without saving."))
                    .child(
                        actions()
                            .child(cancel("Cancel"))
                            .child(button("close-tab-discard", "Discard", !busy).on_click(
                                cx.listener(|shell, _: &ClickEvent, window, cx| {
                                    shell.answer_close_tab(false, window, cx)
                                }),
                            ))
                            .child(
                                primary_button("close-tab-save", "Save", p.accent, !busy).on_click(
                                    cx.listener(|shell, _: &ClickEvent, window, cx| {
                                        shell.answer_close_tab(true, window, cx)
                                    }),
                                ),
                            ),
                    )
            }
            _ => confirm_panel("confirm-dialog", ""),
        }
    }
}
