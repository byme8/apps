use gpui::{ClickEvent, Context, Stateful, prelude::*};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::lsp_hub::LspGlobal;
use super::lsp_keys::back_label;
use super::shell::Shell;
use crate::lsp::{ServerKind, Status};

fn word(status: &Status) -> String {
    match status {
        Status::Starting => "starting…".into(),
        Status::Indexing { .. } => "Indexing…".into(),
        Status::Ready => "Ready".into(),
        Status::NotFound => "not found".into(),
        Status::Crashed(_) => "crashed".into(),
    }
}

fn detail(kind: ServerKind, status: &Status) -> String {
    let name = kind.program();
    match status {
        Status::Starting => format!("{name} is starting."),
        Status::Indexing { message: Some(m) } => format!("{name} is indexing: {m}"),
        Status::Indexing { message: None } => format!("{name} is indexing."),
        Status::Ready => format!("{name} is ready."),
        Status::NotFound => format!("{name} was not found on PATH."),
        Status::Crashed(why) => format!("{name} stopped: {why}. It restarts on the next request."),
    }
}

impl Shell {
    pub fn lsp_control(&mut self, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        let on = self.lsp_enabled(cx);
        let statuses = cx
            .try_global::<LspGlobal>()
            .and_then(|g| g.hub.as_ref())
            .map(|h| h.statuses())
            .unwrap_or_default();
        let (label, tooltip) = if !on {
            (
                "Enable LSP".to_string(),
                "Turn on code navigation through language servers for this repository".to_string(),
            )
        } else {
            let label = match statuses.as_slice() {
                [] => "LSP on".to_string(),
                [(_, s)] => format!("LSP: {}", word(s)),
                many => many
                    .iter()
                    .map(|(k, s)| format!("{} {}", k.program(), word(s)))
                    .collect::<Vec<_>>()
                    .join(" · "),
            };
            let mut lines: Vec<String> = statuses.iter().map(|(k, s)| detail(*k, s)).collect();
            if lines.is_empty() {
                lines.push("A server starts when a working-tree file is shown.".into());
            }
            lines.push(format!(
                "F12 definition, Shift+F12 usages, Ctrl+F12 implementations, {} back.",
                back_label()
            ));
            lines.push("Click to turn LSP off for this repository.".into());
            (label, lines.join("\n"))
        };
        quiet_button("title-lsp", label, true)
            .occlude()
            .flex_none()
            .debug_selector(|| "title-lsp".into())
            .hoverable_tooltip(tip(tooltip))
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.toggle_lsp(cx)))
    }
}
