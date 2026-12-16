use gpui::{ClickEvent, Context, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{space, text};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::key_label::any_label;
use super::lsp_hub::LspGlobal;
use super::lsp_keys::{FindImplementations, FindUsages, GoBack, GoToDefinition};
use super::lsp_scope::ScopeModel;
use super::shell::Shell;
use crate::lsp::{ServerKind, Status, crash_is_permanent};

pub fn word(status: &Status) -> String {
    match status {
        Status::Starting => "starting…".into(),
        Status::Indexing { .. } => "Indexing…".into(),
        Status::Ready => "Ready".into(),
        Status::NotFound => "not found".into(),
        Status::Crashed(_) => "crashed".into(),
    }
}

fn detail(kind: ServerKind, status: &Status, model: &ScopeModel) -> String {
    let name = match model.current(kind) {
        Some(choice) => format!("{} ({})", kind.program(), choice.path),
        None => kind.program().to_owned(),
    };
    match status {
        Status::Starting => format!("{name} is starting."),
        Status::Indexing { message: Some(m) } => format!("{name} is indexing: {m}"),
        Status::Indexing { message: None } => format!("{name} is indexing."),
        Status::Ready => format!("{name} is ready."),
        Status::NotFound => format!("{name} was not found on PATH."),
        Status::Crashed(why) if crash_is_permanent(why) => format!(
            "{name} stopped: {why}. It starts again after you pick another selection or turn LSP off and on."
        ),
        Status::Crashed(why) => format!(
            "{name} stopped: {why}. It restarts on a request after a short wait, or at once if you turn LSP off and on."
        ),
    }
}

impl Shell {
    pub fn lsp_control(&mut self, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        let on = self.lsp_enabled(cx);
        let g = cx.try_global::<LspGlobal>();
        let statuses = g
            .and_then(|g| g.hub.as_ref())
            .map(|h| h.statuses())
            .unwrap_or_default();
        let model = g.map(|g| g.scopes.clone()).unwrap_or_default();
        let button = g.map(|g| g.button.clone()).unwrap_or_default();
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
            let mut lines: Vec<String> = statuses
                .iter()
                .map(|(k, s)| detail(*k, s, &model))
                .collect();
            if lines.is_empty() {
                lines.push("A server starts when a working-tree file is shown.".into());
            }
            lines.push(format!(
                "{} definition, {} usages, {} implementations, {} back.",
                any_label(&GoToDefinition, cx),
                any_label(&FindUsages, cx),
                any_label(&FindImplementations, cx),
                any_label(&GoBack, cx)
            ));
            lines.push("Click to choose what each server loads, or turn LSP off.".into());
            (label, lines.join("\n"))
        };
        let control = quiet_button("status-lsp", label, true)
            .occlude()
            .flex_none()
            .h(px(text::LINE_SMALL))
            .px(px(space::ITEM_X / 2.0))
            .text_size(px(text::SMALL))
            .debug_selector(|| "status-lsp".into())
            .hoverable_tooltip(tip(tooltip))
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                if on {
                    shell.open_lsp_popover(window, cx);
                } else {
                    shell.toggle_lsp(cx);
                }
            }));
        div()
            .flex_none()
            .on_children_prepainted(move |bounds, _, _| button.set(bounds.first().copied()))
            .child(control)
            .id("status-lsp-anchor")
    }
}
