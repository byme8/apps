use gpui::{AnyElement, ClickEvent, Context, IntoElement, PathPromptOptions, div, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::split::split;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::{button, quiet_button, tip};

use super::branches::short_ref;
use super::keys::{SEARCH_CONTEXT, SearchToList};
use super::shell::{Pane, Shell, View};

const FILTER_WIDTH: f32 = 320.0;
const EMPTY_WIDTH: f32 = 520.0;
const EMPTY_TOP: f32 = 120.0;

impl Shell {
    pub fn body(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.repo.is_none() {
            if self.opening {
                return empty_note("Opening repository...").into_any_element();
            }
            return self.empty_state(cx);
        }
        let center = match (self.view, self.compare.clone()) {
            (View::Compare, Some(compare)) => compare.into_any_element(),
            _ => {
                let diff = self
                    .diff
                    .clone()
                    .map(|d| d.into_any_element())
                    .unwrap_or_else(|| div().into_any_element());
                let details = self.details_pane(cx);
                let bottom = split("bottom-split", &self.splits.bottom, details, diff);
                let log = self.log_pane(cx);
                split("center-split", &self.splits.center, log, bottom).into_any_element()
            }
        };
        let right = div()
            .flex()
            .flex_col()
            .size_full()
            .child(self.view_row(cx))
            .child(div().flex_1().min_h_0().child(center));
        let branches = self.branch_pane(cx);
        split("outer-split", &self.splits.outer, branches, right).into_any_element()
    }

    fn view_row(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let tab = |id: &'static str, label: String, view: View, active: bool| {
            quiet_button(id, label, true)
                .when(active, |b| b.bg(p.select).text_color(p.text_strong))
                .on_click(
                    cx.listener(move |shell, _: &ClickEvent, _, cx| shell.show_view(view, cx)),
                )
        };
        let tabs = self.compare_refs.clone().map(|(a, b)| {
            let (a, b) = (short_ref(&a), short_ref(&b));
            div()
                .flex()
                .flex_none()
                .gap(px(2.0))
                .child(tab(
                    "view-log",
                    "Log".into(),
                    View::Log,
                    self.view == View::Log,
                ))
                .child(tab(
                    "view-compare",
                    format!("Compare {a} ↔ {b}"),
                    View::Compare,
                    self.view == View::Compare,
                ))
        });
        let filter = (self.view == View::Log).then(|| {
            div()
                .key_context(SEARCH_CONTEXT)
                .on_action(cx.listener(|shell, _: &SearchToList, window, cx| {
                    shell.pane = Pane::Log;
                    window.focus(&shell.focus, cx);
                }))
                .flex_shrink(1.0)
                .w(px(FILTER_WIDTH))
                .min_w(px(160.0))
                .child(self.log_filter.clone())
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .p(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .bg(p.panel)
            .children(tabs)
            .children(filter)
            .child(div().flex_1())
            .child(
                div()
                    .flex_none()
                    .text_color(p.text_dim)
                    .child(self.scope_label()),
            )
            .child(
                quiet_button("refresh", "Refresh", true)
                    .flex_none()
                    .tooltip(tip("Reload branches and history (F5)"))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.refresh(cx))),
            )
    }

    fn empty_state(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let error = self.repo_error.clone();
        div()
            .size_full()
            .flex()
            .justify_center()
            .pt(px(EMPTY_TOP))
            .child(
                div()
                    .w(px(EMPTY_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_X * 1.5))
                    .child(div().text_size(px(text::HEADING)).text_color(p.text_strong).child("No repository open"))
                    .children(error.map(|e| div().text_color(p.danger_text).child(e)))
                    .child(div().text_color(p.text_dim).child(
                        "Start NoBS Git with a repository folder as its argument, or run it from inside one. You can also choose a folder now.",
                    ))
                    .child(
                        div().flex().child(
                            button("choose-folder", "Choose folder...", true)
                                .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.choose_folder(cx))),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open repository".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |shell, cx| shell.open_path(path, true, cx));
        })
        .detach();
    }
}
