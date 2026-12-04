use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{AppContext, ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::dialog::{actions, checkbox, confirm_panel, subtitle};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, primary_button, tip};

use super::dialogs::{Dialog, body as dialog_body, inset, row};
use super::ops_ui::{OpAction, branch_count};
use super::shell::Shell;
use crate::git::ops;

const SPINNER_SIZE: f32 = 14.0;

#[derive(Default)]
pub struct Cleanup {
    pub list: Option<Result<Vec<(String, bool)>, String>>,
    pub generation: u64,
}

static LOAD_GEN: AtomicU64 = AtomicU64::new(0);

impl Cleanup {
    pub fn checked(&self) -> Vec<String> {
        match &self.list {
            Some(Ok(rows)) => rows.iter().filter(|r| r.1).map(|r| r.0.clone()).collect(),
            _ => Vec::new(),
        }
    }
}

impl Shell {
    pub fn cleanup(&self) -> Option<&Cleanup> {
        match &self.ops.dialog {
            Some(Dialog::Cleanup(c)) => Some(c),
            _ => None,
        }
    }

    fn cleanup_mut(&mut self) -> Option<&mut Cleanup> {
        match &mut self.ops.dialog {
            Some(Dialog::Cleanup(c)) => Some(c),
            _ => None,
        }
    }

    pub fn open_cleanup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.picker.take().is_some() {
            window.focus(&self.focus, cx);
        }
        self.ops.dialog = Some(Dialog::Cleanup(Cleanup::default()));
        self.load_cleanup(cx);
    }

    pub fn load_cleanup(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let generation = LOAD_GEN.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(c) = self.cleanup_mut() {
            c.generation = generation;
        }
        let task = cx.background_spawn(async move { ops::gone_merged(&repo) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |shell, cx| {
                if let Some(c) = shell.cleanup_mut()
                    && c.generation == generation
                {
                    c.list = Some(
                        found
                            .map(|names| names.into_iter().map(|n| (n, true)).collect())
                            .map_err(|e| e.message),
                    );
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn toggle_cleanup(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(Cleanup {
            list: Some(Ok(rows)),
            ..
        }) = self.cleanup_mut()
            && let Some(row) = rows.get_mut(i)
        {
            row.1 = !row.1;
        }
        cx.notify();
    }

    pub fn cleanup_delete(&mut self, cx: &mut Context<Self>) {
        let names = self.cleanup().map(Cleanup::checked).unwrap_or_default();
        if names.is_empty() {
            return;
        }
        self.ops.dialog = None;
        self.run_op(OpAction::DeleteMany(names), cx);
    }

    pub fn cleanup_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let busy = self.busy();
        let list = self.cleanup().and_then(|c| c.list.clone());
        let checked = self.cleanup().map_or(0, |c| c.checked().len());
        let body = match list {
            None => dialog_body(
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::ITEM_X))
                    .text_color(p.text_dim)
                    .child(spinner(
                        self.ops.started.elapsed().as_secs_f64(),
                        SPINNER_SIZE,
                        p.text_dim,
                    ))
                    .child("Looking for branches..."),
            )
            .into_any_element(),
            Some(Err(e)) => {
                dialog_body(div().text_color(p.danger_text).child(e)).into_any_element()
            }
            Some(Ok(rows)) if rows.is_empty() => {
                dialog_body(empty_note("No merged branches whose remote is gone."))
                    .into_any_element()
            }
            Some(Ok(rows)) => {
                let rows = rows.into_iter().enumerate().map(|(i, (name, on))| {
                    row()
                        .child(
                            checkbox(format!("cleanup-{i}"), name, on).on_click(cx.listener(
                                move |shell, _: &ClickEvent, _, cx| shell.toggle_cleanup(i, cx),
                            )),
                        )
                        .into_any_element()
                });
                let scroll = &self.chrome.dialog.scroll;
                inset("cleanup-list", scroll, rows.collect::<Vec<_>>()).into_any_element()
            }
        };
        let delete_label = if checked == 0 {
            "Delete".to_string()
        } else {
            format!("Delete {}", branch_count(checked))
        };
        confirm_panel("cleanup-dialog", "Clean up branches")
            .child(subtitle(
                "Local branches merged into the current branch whose remote branch is gone. Fetch first so gone branches are detected.",
            ))
            .child(body)
            .child(
                actions()
                    .child(
                        button("cleanup-fetch", "Fetch", !busy)
                            .hoverable_tooltip(tip("Fetch from every remote and prune branches deleted there"))
                            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                                shell.run_op(OpAction::Fetch, cx)
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        button("cleanup-cancel", "Cancel", true)
                            .when_some(self.cancel_focus(), |b, h| b.track_focus(&h))
                            .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                                shell.close_overlay(window, cx);
                            })),
                    )
                    .child(
                        primary_button("cleanup-delete", delete_label, p.danger, checked > 0 && !busy)
                            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.cleanup_delete(cx))),
                    ),
            )
    }
}
