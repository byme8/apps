use gpui::{ClickEvent, Context, Div, Role, div, prelude::*, px};

use crate::app::{Action, DiskView};
use crate::ops::format_size;
use crate::state::AppState;
use crate::theme::{self, space, text};
use ui_kit_gpui::widgets::{self, labelled, tip};

pub(super) fn marked_list(s: &AppState, busy: bool, cx: &mut Context<DiskView>) -> Div {
    let tree = s.tree.as_ref().expect("inspector needs a tree");
    let marked = s.marked_sorted();
    let heading = || {
        div()
            .text_size(px(text::SECTION))
            .font_weight(theme::STRONG)
    };
    let mut header = div().flex().items_center().justify_between().child(
        heading()
            .text_color(theme::palette().text_strong)
            .child("Marked for removal"),
    );
    if !marked.is_empty() {
        header = header.child(
            heading()
                .text_color(theme::palette().danger_text)
                .child(format_size(s.marked_total())),
        );
    }
    let col = div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .mt(px(4.0))
        .child(header);
    if marked.is_empty() {
        return col.child(div().text_color(theme::palette().text_dim).child(
            "Nothing marked yet. Press Space on an item to collect it here, \
             then remove everything in one go.",
        ));
    }

    let n = marked.len();
    let label = format!(
        "Move {n} item{} to Recycle Bin…",
        if n == 1 { "" } else { "s" }
    );
    let mut primary = widgets::primary_button(
        "marked-delete",
        label.clone(),
        theme::palette().accent,
        !busy,
    );
    if !busy {
        let items = marked.clone();
        primary = primary.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.dispatch(Action::Delete(items.clone(), false), cx)
        }));
    }
    primary = primary.debug_selector(|| "marked delete".into());
    let clear = widgets::button("marked-clear", "Clear", true).on_click(
        cx.listener(|this, _: &ClickEvent, _, cx| this.dispatch(Action::ClearMarked, cx)),
    );
    let mut list = div()
        .id("marked-list")
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .mt(px(2.0))
        .role(Role::List)
        .aria_label("Marked for removal");
    for &m in &marked {
        let item = tree.get(m);
        let name = div()
            .id(("marked-name", m))
            .flex_1()
            .min_w_0()
            .truncate()
            .cursor_pointer()
            .text_color(theme::palette().text)
            .hover(|st| st.text_color(theme::palette().text_strong))
            .hoverable_tooltip(tip(tree.path(m).display().to_string()))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.dispatch(Action::GoTo(m), cx)),
            )
            .child(item.name.clone());
        let unmark = div()
            .id(("marked-unmark", m))
            .flex_none()
            .px(px(4.0))
            .cursor_pointer()
            .text_size(px(16.0))
            .text_color(theme::palette().text_dim)
            .hover(|st| st.text_color(theme::palette().text_strong))
            .hoverable_tooltip(tip("Unmark"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::ToggleMark(m), cx)
            }))
            .child("×");
        list = list.child(
            div()
                .id(("marked-item", m))
                .role(Role::ListItem)
                .aria_label(item.name.clone())
                .flex()
                .items_center()
                .gap(px(space::ITEM_X))
                .h(px(24.0))
                .opacity(s.mark_progress(m))
                .child(labelled(name, item.name.clone()))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::palette().text_dim)
                        .child(format_size(item.size)),
                )
                .child(labelled(unmark, format!("Unmark {}", item.name))),
        );
    }
    col.child(
        div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(labelled(primary, label))
            .child(labelled(clear, "Clear")),
    )
    .child(list)
}
