use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gpui::{ClickEvent, Context, Div, MouseButton, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::tip;

use super::shell::Shell;
use crate::git::identity::{self, Identity, Setting};

const CELL_WIDTH: f32 = 220.0;
const CELL_GROUP: &str = "recent-identity";

#[derive(Default)]
pub struct Identities {
    known: HashMap<PathBuf, Option<Identity>>,
}

impl Identities {
    pub fn clear(&mut self) {
        self.known.clear();
    }

    pub fn get(&self, path: &Path) -> Option<&Identity> {
        self.known.get(path).and_then(Option::as_ref)
    }

    pub fn set(&mut self, path: PathBuf, value: Identity) {
        self.known.insert(path, Some(value));
    }
}

fn origin(s: Option<&Setting>) -> String {
    match s {
        None => "not set".into(),
        Some(s) if s.is_local() => "this repository".into(),
        Some(s) => format!("{} config", s.scope),
    }
}

fn tooltip(id: &Identity) -> String {
    format!(
        "Commits here are signed by this author. Name from {}, email from {}. Click to change it for this repository.",
        origin(id.name.as_ref()),
        origin(id.email.as_ref()),
    )
}

impl Shell {
    pub fn load_identities(&mut self, cx: &mut Context<Self>) {
        let missing: Vec<PathBuf> = self
            .recent
            .iter()
            .filter(|r| r.exists() && !self.start.identities.known.contains_key(&r.path))
            .map(|r| r.path.clone())
            .collect();
        if missing.is_empty() {
            return;
        }
        for path in &missing {
            self.start.identities.known.insert(path.clone(), None);
        }
        let task = cx.background_spawn(async move {
            missing
                .into_iter()
                .map(|p| {
                    let id = identity::read(&p);
                    (p, id)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let read = task.await;
            let _ = this.update(cx, |shell, cx| {
                for (path, id) in read {
                    shell.start.identities.set(path, id);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn identity_cell(
        &self,
        i: usize,
        path: &Path,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let id = self.start.identities.get(path).filter(|id| id.repo)?;
        let p = palette();
        let line = |s: &Option<Setting>, missing: &str| {
            let (text, color, lit) = match s {
                None => (missing.to_string(), p.danger_text, p.danger_text),
                Some(s) if s.is_local() => (s.value.clone(), p.text, p.text),
                Some(s) => (format!("{} · {}", s.value, s.scope), p.text_dim, p.text),
            };
            div()
                .truncate()
                .text_color(color)
                .group_hover(CELL_GROUP, move |s| s.text_color(lit))
                .child(text)
        };
        let first = line(&id.name, "No author name");
        let second = line(&id.email, "No email");
        let path = path.to_path_buf();
        Some(
            div()
                .id(("recent-identity", i))
                .group(CELL_GROUP)
                .flex()
                .flex_col()
                .flex_none()
                .w(px(CELL_WIDTH))
                .px(px(space::ITEM_X))
                .py(px(2.0))
                .rounded(px(radius::ROW))
                .text_size(px(text::SMALL))
                .hover(move |s| s.bg(p.raised_hover))
                .hoverable_tooltip(tip(tooltip(id)))
                .child(first)
                .child(second)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    shell.open_identity(path.clone(), window, cx);
                })),
        )
    }
}
