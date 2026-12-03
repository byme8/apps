use gpui::{AnyElement, Context, SharedString, Window, div, list, prelude::*, px};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::table::{Cell, Disclosure, TreeRow, note_row, tree_row_tinted};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{quiet_button, tip};

use crate::ui::format;

use super::commits::plural;
use super::files::status_color;
use super::load::Slot;
use super::tree::status_name;
use super::view::CompareView;

const MESSAGE_MAX_HEIGHT: f32 = 160.0;
const STATUS_WIDTH: f32 = 36.0;

impl CompareView {
    fn commit_file_row(&mut self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(inspect) = &self.inspect else {
            return div().into_any_element();
        };
        let Some(f) = inspect
            .details
            .ready()
            .and_then(|d| d.files.get(i))
            .cloned()
        else {
            return div().into_any_element();
        };
        let color = status_color(f.status, false);
        let what = status_name(f.status);
        let tooltip = match &f.old_path {
            Some(old) => format!("{} ({what} from {old})", f.path),
            None => format!("{} ({what})", f.path),
        };
        let r = TreeRow {
            name: f.path.clone().into(),
            depth: 0,
            disclosure: Disclosure::Leaf,
            cells: vec![Cell {
                number: f.status.to_string().into(),
                unit: SharedString::default(),
                color,
                width: STATUS_WIDTH,
                unit_slot: Some(0.0),
                tooltip: Some(what.into()),
            }],
            selected: inspect.selected == Some(i),
            tooltip: tooltip.into(),
        };
        tree_row_tinted(("commit-file", i), r, color, |_, _| {})
            .on_click(cx.listener(move |v, _, _, cx| v.select_commit_file(i, cx)))
            .into_any_element()
    }

    pub(super) fn inspect_area(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let Some(inspect) = &self.inspect else {
            return div().into_any_element();
        };
        let back = quiet_button("inspect-back", "Back to changed files", true)
            .tooltip(tip(
                "Return to the files that differ between the two branches",
            ))
            .on_click(cx.listener(|v, _, _, cx| v.close_inspect(cx)));
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .px(px(space::INSET_PAD))
            .py(px(space::ITEM_Y))
            .border_b_1()
            .border_color(p.line)
            .child(back)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(p.text_dim)
                    .font_family(ui_kit_gpui::diff_view::MONO_PREFERENCE[0])
                    .text_size(px(text::MONOSPACE))
                    .child(format::short(&inspect.hash).to_string()),
            );
        let body = match &inspect.details {
            Slot::Loading => note_row("Loading the commit\u{2026}", 0).into_any_element(),
            Slot::Failed(e) => {
                note_row(format!("This commit could not be read: {e}"), 0).into_any_element()
            }
            Slot::Ready(d) => {
                let (subject, rest) = d.message.split_once('\n').unwrap_or((&d.message, ""));
                let meta = format!("{} \u{00b7} {}", d.author, format::date(d.author_time));
                let message = div()
                    .id("inspect-message")
                    .flex_none()
                    .max_h(px(MESSAGE_MAX_HEIGHT))
                    .overflow_y_scroll()
                    .track_scroll(&inspect.message)
                    .p(px(space::INSET_PAD))
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .child(
                        div()
                            .font_weight(theme::STRONG)
                            .text_color(p.text_strong)
                            .child(subject.to_string()),
                    )
                    .children(
                        (!rest.trim().is_empty())
                            .then(|| div().text_color(p.text).child(rest.trim().to_string())),
                    )
                    .child(
                        div()
                            .text_size(px(text::SMALL))
                            .text_color(p.text_dim)
                            .child(meta),
                    );
                let heading = div()
                    .flex_none()
                    .px(px(space::INSET_PAD))
                    .py(px(space::ITEM_Y))
                    .border_t_1()
                    .border_color(p.line)
                    .font_weight(theme::STRONG)
                    .text_color(p.text_strong)
                    .child(format!(
                        "Changed in this commit ({})",
                        plural(d.files.len(), "file", "files")
                    ));
                let rows = list(
                    inspect.files.clone(),
                    cx.processor(|this: &mut CompareView, i: usize, _: &mut Window, cx| {
                        this.commit_file_row(i, cx)
                    }),
                )
                .size_full();
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .child(message)
                            .child(scrollbar("inspect-message-bar", inspect.message.clone())),
                    )
                    .child(heading)
                    .child(
                        div().relative().flex_1().min_h_0().child(rows).child(
                            div()
                                .absolute()
                                .inset_0()
                                .child(scrollbar("inspect-files-bar", inspect.files.clone())),
                        ),
                    )
                    .into_any_element()
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(p.canvas)
            .child(top)
            .child(body)
            .into_any_element()
    }
}
