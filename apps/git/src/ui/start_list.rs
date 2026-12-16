use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{AppContext, Context, Entity, Focusable, Subscription, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::identity::Identities;
use super::shell::Shell;
use super::start_tree::{self, Row};

#[derive(Default)]
pub struct StartState {
    pub identities: Identities,
    pub closed: HashSet<String>,
    pub sel_folder: Option<String>,
    filter: Option<(Entity<TextField>, Subscription)>,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

impl Shell {
    pub fn start_query(&self, cx: &gpui::App) -> String {
        self.start
            .filter
            .as_ref()
            .map(|(f, _)| f.read(cx).text().to_string())
            .unwrap_or_default()
    }

    pub fn start_rows(&self, cx: &gpui::App) -> Vec<Row> {
        start_tree::rows(
            &self.recent,
            home().as_deref(),
            &self.start_query(cx),
            &self.start.closed,
        )
    }

    pub fn start_filter(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextField> {
        if let Some((f, _)) = &self.start.filter {
            return f.clone();
        }
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Find a repository by name or folder")
                .with_label("Find a repository")
        });
        let events = cx.subscribe_in(&field, window, |shell, f, e: &TextFieldEvent, w, cx| {
            match e {
                TextFieldEvent::Changed => {
                    let first = shell.start_rows(cx).into_iter().find_map(|r| match r {
                        Row::Leaf { index, .. } => Some(index),
                        Row::Folder { .. } => None,
                    });
                    shell.start.sel_folder = None;
                    shell.start_sel = first.unwrap_or(0);
                }
                TextFieldEvent::Cancel => f.update(cx, |f, cx| f.set_text("", cx)),
                TextFieldEvent::Submit => shell.start_activate(w, cx),
            }
            cx.notify();
        });
        let focus = field.focus_handle(cx);
        window.focus(&focus, cx);
        self.start.filter = Some((field.clone(), events));
        field
    }
}
