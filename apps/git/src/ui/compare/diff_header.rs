use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use ui_kit_gpui::diff_view::DiffMode as ViewMode;
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{icon_button, labelled, quiet_button, tip};

use super::diff_pane::{FileDiffPane, PaneState};

const FIND_WIDTH: f32 = 144.0;
const FIND_MIN_WIDTH: f32 = 72.0;
const FIND_SHRINK: f32 = 100.0;
const STATUS_MIN_WIDTH: f32 = 64.0;
const TITLE_MIN_WIDTH: f32 = 80.0;
const MAGNIFIER: char = '\u{E30C}';

impl FileDiffPane {
    pub fn step_change(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.view.update(cx, |v, cx| {
            if forward {
                v.next_change(cx);
            } else {
                v.prev_change(cx);
            }
        });
    }

    pub(super) fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find_open = true;
        self.find.update(cx, |f, cx| {
            f.focus(window, cx);
            f.select_all(cx);
        });
        cx.notify();
    }

    fn title_text(&self) -> String {
        let Some(t) = &self.title else {
            return String::new();
        };
        match &t.old_path {
            Some(old) if *old != t.path => format!("{old} \u{2192} {}", t.path),
            _ => t.path.clone(),
        }
    }

    fn find_status(&self, cx: &Context<Self>) -> String {
        let view = self.view.read(cx);
        if self.find.read(cx).text().is_empty() {
            return String::new();
        }
        match (view.match_count(), view.current_match()) {
            (0, _) => "No matches".into(),
            (n, Some(i)) => format!("{} of {n}", i + 1),
            (n, None) => format!("{n} found"),
        }
    }

    fn find_control(&self, status: String, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let open = self.find_open || !self.find.read(cx).text().is_empty();
        if !open {
            return labelled(
                icon_button("diff-find", MAGNIFIER, None, true),
                "Find in diff",
            )
            .flex_none()
            .hoverable_tooltip(tip(format!(
                "Find in diff ({})",
                crate::ui::keys::chord_label("f")
            )))
            .on_click(cx.listener(|this, _, window, cx| this.open_find(window, cx)))
            .into_any_element();
        }
        div()
            .flex()
            .flex_shrink(FIND_SHRINK)
            .min_w(px(FIND_MIN_WIDTH))
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .child(
                div()
                    .w(px(FIND_WIDTH))
                    .min_w(px(FIND_MIN_WIDTH))
                    .flex_shrink(1.0)
                    .child(self.find.clone()),
            )
            .when(!status.is_empty(), |d| {
                d.child(
                    div()
                        .flex_none()
                        .min_w(px(STATUS_MIN_WIDTH))
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(status),
                )
            })
            .into_any_element()
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let ready = matches!(self.state, PaneState::Ready);
        let (added, removed) = if ready {
            self.view.read(cx).counts()
        } else {
            (0, 0)
        };
        let unified = self.view.read(cx).mode() == ViewMode::Unified;
        let auto = ready && self.view.read(cx).auto_unified();
        let (mode_glyph, mode_hint) = match (auto, unified) {
            (true, _) if removed == 0 => (
                glyph::LIST,
                "Unified: a file that is entirely new is always shown unified",
            ),
            (true, _) => (
                glyph::LIST,
                "Unified: a file that is entirely deleted is always shown unified",
            ),
            (false, true) => (
                glyph::LIST,
                "Unified: click to show the two sides next to each other",
            ),
            (false, false) => (
                glyph::SPLIT_HORIZONTAL,
                "Side by side: click to show both sides in one column",
            ),
        };
        let caption = self.title.as_ref().and_then(|t| t.caption.clone());
        let name = div()
            .flex()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_w(px(TITLE_MIN_WIDTH))
            .items_center()
            .gap(px(space::ITEM_X))
            .overflow_hidden()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(p.text_strong)
                    .font_weight(theme::MEDIUM)
                    .child(if self.view.read(cx).is_dirty() {
                        format!("\u{25CF} {}", self.title_text())
                    } else {
                        self.title_text()
                    }),
            )
            .children(caption.map(|c| div().flex_none().text_color(p.text_dim).child(c)));
        let counts = div()
            .flex()
            .flex_none()
            .gap(px(space::ITEM_X))
            .mr(px(space::ITEM_X))
            .when(ready, |d| {
                d.child(div().text_color(p.success).child(format!("+{added}")))
                    .child(
                        div()
                            .text_color(p.danger_text)
                            .child(format!("\u{2212}{removed}")),
                    )
            });
        let has_changes = ready && self.view.read(cx).change_count() > 0;
        let status = self.find_status(cx);
        let nav = |id: &'static str, g: char, label: &'static str| {
            labelled(icon_button(id, g, None, has_changes), label).flex_none()
        };
        let controls = div()
            .flex()
            .flex_shrink(1.0)
            .min_w_0()
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .child(counts)
            .child(self.find_control(status, cx))
            .child(
                nav("diff-prev-change", glyph::CARET_UP, "Previous change")
                    .hoverable_tooltip(tip("Previous change (Shift+F7)"))
                    .on_click(cx.listener(|this, _, _, cx| this.step_change(false, cx))),
            )
            .child(
                nav("diff-next-change", glyph::CARET_DOWN, "Next change")
                    .hoverable_tooltip(tip("Next change (F7)"))
                    .on_click(cx.listener(|this, _, _, cx| this.step_change(true, cx))),
            )
            .child(
                labelled(
                    icon_button("diff-mode", mode_glyph, None, !auto),
                    "Diff layout",
                )
                .flex_none()
                .hoverable_tooltip(tip(mode_hint))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let mode = if unified {
                        ViewMode::SideBySide
                    } else {
                        ViewMode::Unified
                    };
                    this.view.update(cx, |v, cx| v.set_mode(mode, cx));
                })),
            )
            .child(self.wrap_toggle(cx));
        let image = self.showing_image();
        let svg_toggle = (ready && self.image.is_some() && self.has_text).then(|| {
            let (label, hint) = if image {
                ("Rendered", "Show the SVG source as a text diff")
            } else {
                ("Text", "Show the rendered image")
            };
            quiet_button("diff-svg-mode", label, true)
                .flex_none()
                .hoverable_tooltip(tip(hint))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_text = !this.show_text;
                    cx.notify();
                }))
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .h(px(super::BAR_HEIGHT))
            .px(px(space::INSET_PAD))
            .border_b_1()
            .border_color(p.line)
            .overflow_hidden()
            .child(name)
            .children(self.edit_unstaged(cx))
            .children(self.sides())
            .when(!image, |d| d.child(controls))
            .children(svg_toggle)
            .into_any_element()
    }
}
