use gpui::{
    AnyElement, App, Bounds, Context, MouseDownEvent, Pixels, Point, Window, anchored, deferred,
    div, point, prelude::*, px,
};
use ui_kit_gpui::diff_view::Side;
use ui_kit_gpui::theme::{self, palette, space};
use ui_kit_gpui::widgets::tip_surface;

use super::diff_pane::{FileDiffPane, PaneState};
use crate::harness::Snippet;
use crate::ui::key_label::binding_label;
use crate::ui::keys::AskAgent;

const CITE_OFFSET: (f32, f32) = (6.0, 10.0);

fn cite_offset() -> Point<Pixels> {
    point(px(CITE_OFFSET.0), px(CITE_OFFSET.1))
}

impl FileDiffPane {
    pub fn snippet(&self, cx: &App) -> Option<Snippet> {
        if !matches!(self.state, PaneState::Ready) || self.showing_image() {
            return None;
        }
        let title = self.title.as_ref()?;
        let view = self.view.read(cx);
        let text = view.selected_text().filter(|t| !t.trim().is_empty())?;
        let selected = view.selected_lines();
        let old_side = matches!(selected, Some((Side::Old, ..)));
        let path = match (&title.old_path, old_side) {
            (Some(old), true) => old.clone(),
            _ => title.path.clone(),
        };
        let snippet = Snippet {
            path,
            old_side,
            lines: selected.map(|(_, first, last)| (first, last)),
            text,
            ..Snippet::default()
        };
        Some(match view.selected_span() {
            Some((side, start, end)) => snippet.with_context(view.side_lines(side), start, end),
            None => snippet,
        })
    }

    pub(super) fn middle_click(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut App) {
        if self.view.read(cx).selection_contains(e.position) {
            window.dispatch_action(Box::new(AskAgent), cx);
        }
    }

    pub fn hide_cite(&mut self, cx: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        self.view
            .update(cx, |v, cx| v.scroll_selection_into_view(cx));
        let view = self.view.read(cx);
        self.cite_hidden = view.selection_released_at();
        let near = view.selection_bounds();
        cx.notify();
        near
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.view.update(cx, |v, cx| v.clear_selection(cx));
    }

    pub(super) fn cite_popup(&self, cx: &App) -> Option<AnyElement> {
        if !matches!(self.state, PaneState::Ready) || self.showing_image() {
            return None;
        }
        let at = self
            .view
            .read(cx)
            .selection_released_at()
            .filter(|at| self.cite_hidden != Some(*at))?;
        let at = at + cite_offset();
        let p = palette();
        let cite = tip_surface()
            .id("diff-cite")
            .occlude()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .cursor_pointer()
            .hover(|s| s.bg(p.control_hover))
            .child(
                div()
                    .text_color(p.text_strong)
                    .font_weight(theme::MEDIUM)
                    .child("Cite"),
            )
            .children(binding_label(&AskAgent, cx).map(|k| div().text_color(p.text_dim).child(k)))
            .on_click(|_, window, cx| window.dispatch_action(Box::new(AskAgent), cx));
        let popup = anchored().position(at).snap_to_window().child(cite);
        Some(deferred(popup).with_priority(1).into_any_element())
    }
}
