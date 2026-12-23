use gpui::{AnyElement, Context, ListState, SharedString, div, prelude::*, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::diff_view::MONO_PREFERENCE;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::tip;

use crate::git::record::Commit;

use super::view::{CompareView, Focus};

const HASH_WIDTH: f32 = 64.0;
const AUTHOR_WIDTH: f32 = 140.0;
const EQUIVALENT_ALPHA: f32 = 0.5;
const HEADING_HEIGHT: f32 = 24.0;

pub(super) fn commit_row(
    c: &Commit,
    equivalent: bool,
    selected: bool,
) -> gpui::Stateful<gpui::Div> {
    let p = palette();
    let short: String = c.hash.chars().take(7).collect();
    let mark = if equivalent { "=" } else { "" };
    let row = div()
        .id(SharedString::from(c.hash.clone()))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(ROW_HEIGHT))
        .w_full()
        .overflow_hidden()
        .px(px(space::ROW_INSET_X + space::ITEM_X))
        .rounded(px(radius::ROW))
        .when(selected, |d| d.bg(p.select).text_color(p.text_strong))
        .when(!selected, |d| d.hover(move |s| s.bg(p.control_hover)))
        .child(
            div()
                .flex_none()
                .w(px(HASH_WIDTH))
                .font_family(MONO_PREFERENCE[0])
                .text_size(px(text::MONOSPACE))
                .text_color(p.text_dim)
                .child(format!("{mark}{short}")),
        )
        .child(div().flex_1().min_w_0().truncate().child(c.subject.clone()))
        .child(
            div()
                .flex_none()
                .w(px(AUTHOR_WIDTH))
                .truncate()
                .text_color(p.text_dim)
                .child(c.author.clone()),
        );
    if equivalent {
        row.opacity(EQUIVALENT_ALPHA).hoverable_tooltip(tip(
            "Also on the other side as an equivalent (cherry-picked) commit",
        ))
    } else {
        row.hoverable_tooltip(tip(c.subject.clone()))
    }
}

pub(super) fn clickable(
    row: gpui::Stateful<gpui::Div>,
    list: Focus,
    i: usize,
    cx: &mut Context<CompareView>,
) -> AnyElement {
    row.on_click(cx.listener(move |v, _, _, cx| v.inspect_commit(list, i, cx)))
        .into_any_element()
}

pub(super) fn heading(label: String, extra: Option<AnyElement>) -> impl IntoElement {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(HEADING_HEIGHT))
        .px(px(space::INSET_PAD))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(text::SMALL))
                .font_weight(theme::MEDIUM)
                .text_color(p.text_dim)
                .child(label),
        )
        .children(extra)
}

pub(super) fn note(text: impl Into<SharedString>) -> AnyElement {
    let p = palette();
    div()
        .p(px(space::INSET_PAD))
        .text_color(p.text_dim)
        .child(text.into())
        .into_any_element()
}

pub(super) fn scrolled(id: &'static str, state: &ListState, rows: AnyElement) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(rows)
        .child(
            div()
                .absolute()
                .inset_0()
                .child(scrollbar(id, state.clone())),
        )
}
