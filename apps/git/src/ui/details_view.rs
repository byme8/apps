use gpui::{AnyElement, ClickEvent, Context, IntoElement, Window, div, list, prelude::*, px};
use ui_kit_gpui::columns::{ROW_HEIGHT, empty_note};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::row_fill_mark;
use ui_kit_gpui::status_cell::StatusCell;
use ui_kit_gpui::theme::{self, palette, radius, space, text};

use super::details::Details;
use super::format;
use super::row_look::{self, file_status, split_path};
use super::shell::{Pane, Shell};

const MESSAGE_MAX_HEIGHT: f32 = 240.0;
const PAD: f32 = 12.0;

impl Shell {
    pub fn details_pane(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let d = match &self.details {
            Details::None => {
                return empty_note("Select a commit to see its message and changed files.")
                    .into_any_element();
            }
            Details::Loading(_, None) => {
                return empty_note("Loading the commit...").into_any_element();
            }
            Details::Loading(_, Some(old)) => old.clone(),
            Details::Failed(message) => {
                return empty_note(format!("This commit could not be read: {message}"))
                    .text_color(p.danger_text)
                    .into_any_element();
            }
            Details::Ready(d) => d.clone(),
        };
        let line = |label: &str, value: String| {
            div()
                .flex()
                .gap(px(space::ITEM_X))
                .child(
                    div()
                        .flex_none()
                        .text_color(p.text_dim)
                        .child(label.to_string()),
                )
                .child(div().min_w_0().truncate().child(value))
        };
        let mut meta = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .text_size(px(text::SMALL))
            .text_color(p.text)
            .child(line("Commit", d.hash.clone()))
            .child(line(
                "Author",
                format!(
                    "{} <{}>, {}",
                    d.author,
                    d.author_email,
                    format::date(d.author_time)
                ),
            ));
        if d.committer != d.author || d.committer_time != d.author_time {
            meta = meta.child(line(
                "Committer",
                format!(
                    "{} <{}>, {}",
                    d.committer,
                    d.committer_email,
                    format::date(d.committer_time)
                ),
            ));
        }
        if !d.parents.is_empty() {
            let parents: Vec<&str> = d.parents.iter().map(|h| format::short(h)).collect();
            meta = meta.child(line(
                if d.parents.len() > 1 {
                    "Parents"
                } else {
                    "Parent"
                },
                parents.join(", "),
            ));
        }
        let (subject, body) = d.message.split_once('\n').unwrap_or((&d.message, ""));
        let message = div()
            .id("message")
            .flex_none()
            .max_h(px(MESSAGE_MAX_HEIGHT))
            .overflow_y_scroll()
            .track_scroll(&self.message_scroll)
            .p(px(PAD))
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
                (!body.trim().is_empty())
                    .then(|| div().text_color(p.text).child(body.trim().to_string())),
            )
            .child(meta);
        let files_header = div()
            .flex_none()
            .px(px(PAD))
            .py(px(space::ITEM_Y))
            .border_t_1()
            .border_color(p.line)
            .font_weight(theme::STRONG)
            .text_color(p.text_strong)
            .child(format!("Changed files · {}", format::files(d.files.len())));
        let rows = list(
            self.files_list.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| shell.file_row(i, window, cx)),
        )
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(message)
                    .child(scrollbar("message-bar", self.message_scroll.clone())),
            )
            .child(files_header)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(rows)
                    .child(scrollbar("files-bar", self.files_list.clone())),
            )
            .into_any_element()
    }

    fn file_row(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.details.ready().and_then(|d| d.files.get(i)).cloned() else {
            return div().into_any_element();
        };
        let p = palette();
        let selected = self.file_sel == Some(i);
        let focused = selected && self.pane == Pane::Files && self.focus.is_focused(window);
        let glide = row_look::highlight(&mut self.chrome.files_glide, self.file_sel, i, window);
        let (dir, name) = split_path(&f.path);
        let base = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .size_full()
            .px(px(space::ITEM_X))
            .rounded(px(radius::ROW));
        let inner = row_fill_mark(base, row_look::mark(selected, focused), glide, "file-row")
            .child(
                StatusCell::new(file_status(f.status), name.to_string())
                    .dir(dir.to_string())
                    .strong(selected),
            )
            .children(f.old_path.clone().map(|old| {
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(if selected { p.text_strong } else { p.text_dim })
                    .child(format!("from {old}"))
            }));
        div()
            .id(("file", i))
            .group("file-row")
            .flex_none()
            .w_full()
            .h(px(ROW_HEIGHT))
            .px(px(space::ROW_INSET_X))
            .py(px(space::ROW_INSET_Y))
            .child(inner)
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.pane = Pane::Files;
                shell.select_file(i, cx);
                window.focus(&shell.focus, cx);
            }))
            .into_any_element()
    }
}
