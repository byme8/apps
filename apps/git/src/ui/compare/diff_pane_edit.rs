use std::time::Duration;

use gpui::{AnyElement, Context, Div, Entity, EventEmitter, SharedString, div, prelude::*, px};
use ui_kit_gpui::diff_view::{DiffView, DiffViewEvent, Side};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, primary_button, quiet_button, tip};

use super::diff_load::{self, Source};
use super::diff_pane::{FileDiffPane, PaneState};
use super::diff_save;
use super::diff_title::Title;
use crate::lsp::NavKind;

pub const HIGHLIGHT_DELAY: Duration = Duration::from_millis(250);

pub enum PaneEvent {
    EditUnstaged(String),
    Open {
        path: String,
        line: u32,
        offset: usize,
    },
    Back,
}

impl EventEmitter<PaneEvent> for FileDiffPane {}

fn bar(note: SharedString) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .px(px(space::INSET_PAD))
        .py(px(space::ITEM_Y))
        .border_b_1()
        .border_color(p.line)
        .child(div().flex_1().min_w_0().text_color(p.text).child(note))
}

#[derive(Clone)]
pub struct Pending {
    pub old: Source,
    pub new: Source,
    pub title: Title,
}

impl FileDiffPane {
    pub(super) fn on_view_event(
        &mut self,
        view: Entity<DiffView>,
        event: &DiffViewEvent,
        cx: &mut Context<Self>,
    ) {
        if let &DiffViewEvent::Navigate { side, pos } = event {
            return self.lsp_request(NavKind::Definition, side, pos, cx);
        }
        self.save_note = None;
        let Some(path) = self.title.as_ref().map(|t| t.path.clone()) else {
            return;
        };
        let text = view.read(cx).side_lines(Side::New).join("\n");
        self.lsp_edited(text.clone(), cx);
        self.highlight = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HIGHLIGHT_DELAY).await;
            let roles = cx
                .background_spawn(async move { diff_load::highlight(&path, &text) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.view.update(cx, |v, cx| {
                    v.set_spans(Side::New, diff_load::spans(&roles), cx);
                });
            });
        }));
        cx.notify();
    }

    pub fn save(&mut self, cx: &mut Context<Self>) -> bool {
        let (Some(disk), Some(title)) = (self.disk, self.title.as_ref()) else {
            return false;
        };
        let lines = self.view.read(cx).side_lines(Side::New);
        match diff_save::save(&self.repo, &title.path, &disk, lines) {
            Ok(saved) => {
                self.disk = Some(saved);
                self.disk_changed = None;
                self.save_note = None;
                self.view.update(cx, |v, cx| v.mark_saved(cx));
                self.cache.clear();
                self.shown_stamp = None;
                true
            }
            Err(note) => {
                self.save_note = Some(note.into());
                cx.notify();
                false
            }
        }
    }

    pub(super) fn hold_for_unsaved(
        &mut self,
        old: &Source,
        new: &Source,
        title: &Title,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.view.read(cx).is_dirty() {
            self.pending = None;
            return false;
        }
        if self.title.as_ref().is_none_or(|t| t.path != title.path) {
            self.pending = Some(Pending {
                old: old.clone(),
                new: new.clone(),
                title: title.clone(),
            });
            cx.notify();
        } else {
            self.lsp_drop_jump();
            self.check_disk(cx);
        }
        true
    }

    fn resolve(&mut self, save: Option<bool>, cx: &mut Context<Self>) {
        let Some(p) = self.pending.take() else {
            return;
        };
        match save {
            Some(true) if !self.save(cx) => self.pending = Some(p),
            Some(_) => {
                self.view.update(cx, |v, cx| v.set_editable(false, cx));
                self.load(p.old, p.new, p.title, cx);
            }
            None => self.lsp_drop_jump(),
        }
        cx.notify();
    }

    pub(super) fn edit_unstaged(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let ready = matches!(self.state, PaneState::Ready);
        if !ready || !self.staged || self.view.read(cx).editable() {
            return None;
        }
        let path = self.title.as_ref()?.path.clone();
        Some(
            quiet_button("diff-edit-unstaged", "Edit unstaged changes", true)
                .hoverable_tooltip(tip(
                    "This file also has unstaged changes, so its staged version is read-only: open the unstaged version to edit it",
                ))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(PaneEvent::EditUnstaged(path.clone()));
                })),
        )
    }

    fn disk_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.disk_changed?;
        let path = self.title.as_ref()?.path.clone();
        let note =
            format!("{path} changed on disk. Reload it, or keep your edits and save over it.");
        Some(
            bar(note.into())
                .child(
                    button("disk-reload", "Reload", true)
                        .on_click(cx.listener(|this, _, _, cx| this.reload_disk(cx))),
                )
                .child(
                    quiet_button("disk-keep", "Keep mine", true)
                        .on_click(cx.listener(|this, _, _, cx| this.take_disk(cx))),
                )
                .into_any_element(),
        )
    }

    pub(super) fn unsaved_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.save_note.is_none() && self.pending.is_none() {
            return self.disk_bar(cx);
        }
        let p = palette();
        let note = self.save_note.clone().or_else(|| {
            let path = self.title.as_ref()?.path.clone();
            self.pending.as_ref()?;
            Some(SharedString::from(format!("{path} has unsaved changes.")))
        })?;
        let asking = self.pending.is_some();
        Some(
            bar(note)
                .when(asking, |d| {
                    d.child(
                        primary_button("unsaved-save", "Save", p.accent, true)
                            .on_click(cx.listener(|this, _, _, cx| this.resolve(Some(true), cx))),
                    )
                    .child(
                        button("unsaved-discard", "Discard", true)
                            .on_click(cx.listener(|this, _, _, cx| this.resolve(Some(false), cx))),
                    )
                    .child(
                        quiet_button("unsaved-keep", "Keep editing", true)
                            .on_click(cx.listener(|this, _, _, cx| this.resolve(None, cx))),
                    )
                })
                .into_any_element(),
        )
    }
}
