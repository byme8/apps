use std::path::PathBuf;

use gpui::{
    AnyElement, ClickEvent, Context, Div, MouseButton, PathPromptOptions, Stateful, div,
    prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{card, icon_button, primary_button, tip};

use super::keys::{Down, End, Home, Open, Up};
use super::shell::Shell;
use crate::recent::Recent;

const START_WIDTH: f32 = 560.0;
const START_TOP: f32 = 96.0;
pub const REPO_ROW_HEIGHT: f32 = 44.0;
const LIST_MAX_HEIGHT: f32 = 400.0;

pub fn repo_row(id: impl Into<gpui::ElementId>, r: &Recent, selected: bool) -> Stateful<Div> {
    let p = palette();
    let missing = !r.exists();
    let label = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .when(missing, |d| d.opacity(theme::DISABLED_ALPHA))
        .child(
            div()
                .truncate()
                .font_weight(theme::STRONG)
                .text_color(if selected { p.text_strong } else { p.text })
                .child(r.name()),
        )
        .child(
            div()
                .truncate()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(r.shown()),
        );
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(REPO_ROW_HEIGHT))
        .px(px(space::ITEM_X * 1.5))
        .rounded(px(radius::ROW))
        .cursor_pointer()
        .when(selected, |d| d.bg(p.select))
        .when(!selected, |d| d.hover(move |s| s.bg(p.raised_hover)))
        .child(label)
        .when(missing, |d| {
            d.child(
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child("missing"),
            )
        })
}

impl Shell {
    pub fn start_actions(&self, root: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|s, _: &Up, _, cx| s.start_step(-1, cx)))
            .on_action(cx.listener(|s, _: &Down, _, cx| s.start_step(1, cx)))
            .on_action(cx.listener(|s, _: &Home, _, cx| s.start_step(isize::MIN, cx)))
            .on_action(cx.listener(|s, _: &End, _, cx| s.start_step(isize::MAX, cx)))
            .on_action(cx.listener(|s, _: &Open, window, cx| {
                if s.recent.is_empty() {
                    s.choose_folder(cx);
                } else {
                    s.choose_recent(s.start_sel, window, cx);
                }
            }))
    }

    fn start_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(last) = self.recent.len().checked_sub(1) else {
            return;
        };
        self.start_sel = (self.start_sel as isize)
            .saturating_add(delta)
            .clamp(0, last as isize) as usize;
        cx.notify();
    }

    pub fn choose_recent(
        &mut self,
        index: usize,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.chrome.sidebar.folders
            && let Some(item) = self.recent.get(index)
        {
            let current = self
                .workspace
                .as_ref()
                .map(|ws| &ws.root)
                .or(self.repo.as_ref());
            if current.is_some_and(|root| crate::recent::same(root, &item.path)) {
                let mode = if self.repos_shown() {
                    super::changes::LeftMode::Repos
                } else {
                    super::changes::LeftMode::Branches
                };
                self.navigate_level(Some(mode), window, cx);
                return;
            }
        }
        self.open_recent(index, cx);
    }

    pub fn open_recent(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(r) = self.recent.get(index).cloned() else {
            return;
        };
        self.start_sel = index;
        if r.exists() {
            self.open_path(r.path, true, cx);
        } else {
            self.repo_error = Some(
                format!(
                    "{} no longer exists. Remove it from the list with ×.",
                    r.shown()
                )
                .into(),
            );
            cx.notify();
        }
    }

    pub fn start_screen(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let error = self.repo_error.clone();
        let mut list = div()
            .id("recent-list")
            .flex()
            .flex_col()
            .max_h(px(LIST_MAX_HEIGHT))
            .overflow_y_scroll();
        for (i, r) in self.recent.iter().enumerate() {
            let path: PathBuf = r.path.clone();
            let remove = icon_button(("recent-remove", i), glyph::X, Some(p.text_dim), true)
                .hoverable_tooltip(tip("Remove from the list"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    shell.forget(&path, cx);
                }));
            list = list.child(
                repo_row(("recent", i), r, i == self.start_sel)
                    .child(remove)
                    .on_click(
                        cx.listener(move |shell, _: &ClickEvent, _, cx| shell.open_recent(i, cx)),
                    ),
            );
        }
        let has_recent = !self.recent.is_empty();
        let intro = if has_recent {
            "Pick a repository you opened before, or open another folder."
        } else {
            "Open a folder that holds a Git repository, or a folder of repositories."
        };
        div()
            .size_full()
            .flex()
            .justify_center()
            .pt(px(START_TOP))
            .child(
                div()
                    .w(px(START_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_X * 1.5))
                    .child(
                        div()
                            .text_size(px(text::HEADING))
                            .text_color(p.text_strong)
                            .child("Open a repository"),
                    )
                    .child(div().text_color(p.text_dim).child(intro))
                    .children(error.map(|e| div().text_color(p.danger_text).child(e)))
                    .when(has_recent, |d| {
                        d.child(card().p(px(space::ITEM_X / 2.0)).child(list))
                    })
                    .child(div().flex().child(
                        primary_button("choose-folder", "Open folder...", p.accent, true).on_click(
                            cx.listener(|shell, _: &ClickEvent, _, cx| shell.choose_folder(cx)),
                        ),
                    )),
            )
            .into_any_element()
    }

    pub fn choose_folder(&mut self, cx: &mut Context<Self>) {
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
