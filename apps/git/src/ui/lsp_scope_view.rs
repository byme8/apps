use gpui::{
    AnyElement, ClickEvent, Context, Div, Role, SharedString, Stateful, div, prelude::*, px,
};
use ui_kit_gpui::dialog::popover_panel;
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::dialogs::Dialog;
use super::lsp_hub::LspGlobal;
use super::lsp_scope::ScopeModel;
use super::lsp_title::word;
use super::shell::Shell;
use crate::lsp::{ServerKind, Status};

const NAME_WIDTH: f32 = 104.0;
const STATUS_WIDTH: f32 = 68.0;
const PANEL_WIDTH: f32 = 400.0;
const IDLE: &str = "idle";

fn short_name(kind: ServerKind) -> &'static str {
    match kind {
        ServerKind::TypeScript => "typescript",
        ServerKind::Rust | ServerKind::CSharp => kind.program(),
    }
}

fn note(text: impl Into<SharedString>) -> AnyElement {
    div()
        .px(px(space::ITEM_X))
        .py(px(space::ITEM_Y))
        .text_color(palette().text_dim)
        .child(text.into())
        .into_any_element()
}

fn picker_tip(kind: ServerKind, model: &ScopeModel) -> String {
    let what = match kind {
        ServerKind::CSharp => "The solution csharp-ls loads",
        ServerKind::Rust => "The Cargo.toml rust-analyzer loads",
        ServerKind::TypeScript => "The folder TypeScript files are served from",
    };
    match model.current(kind) {
        Some(choice) => format!("{what}: {}", choice.path),
        None => what.to_owned(),
    }
}

impl Shell {
    pub fn lsp_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let frame = popover_panel()
            .w(px(PANEL_WIDTH))
            .gap(px(space::ITEM_Y))
            .id("lsp-popover")
            .role(Role::Dialog)
            .aria_label("Language servers");
        let g = cx.global::<LspGlobal>();
        let statuses = g.hub.as_ref().map(|h| h.statuses()).unwrap_or_default();
        let model = g.scopes.clone();
        let mut rows: Vec<AnyElement> = Vec::new();
        for kind in ServerKind::ALL {
            let status = statuses.iter().find(|(k, _)| *k == kind).map(|(_, s)| s);
            if status.is_some() || model.list(kind).is_some() {
                rows.push(self.lsp_row(kind, status, &model, cx));
            }
        }
        match &model.candidates {
            None if rows.is_empty() => rows.push(note("Looking for projects…")),
            Some(Err(e)) => rows.push(note(format!("Projects not listed: {e}"))),
            Some(Ok(_)) if rows.is_empty() => rows.push(note(
                "No Rust, TypeScript or C# projects in this repository.",
            )),
            None | Some(Ok(_)) => {}
        }
        let off = quiet_button("lsp-off", "Turn LSP off", true).on_click(cx.listener(
            |shell, _: &ClickEvent, window, cx| {
                shell.close_overlay(window, cx);
                shell.toggle_lsp(cx);
            },
        ));
        let footer = div()
            .flex()
            .flex_none()
            .pt(px(space::ITEM_Y))
            .border_t_1()
            .border_color(palette().line)
            .child(off);
        let list = div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .children(rows);
        frame.child(list).child(footer)
    }

    fn lsp_row(
        &self,
        kind: ServerKind,
        status: Option<&Status>,
        model: &ScopeModel,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = palette();
        let listed = model.list(kind).is_some();
        let (value, detail) = match (&model.candidates, listed) {
            (None, _) => ("Looking…".to_owned(), None),
            _ => model.value(kind),
        };
        let probe = match &self.ops.dialog {
            Some(Dialog::Lsp(popover)) => Some(popover.anchor(kind).probe()),
            _ => None,
        };
        let id = SharedString::from(format!("lsp-pick-{}", kind.key()));
        let picker = select_button(id, value, detail.map(SharedString::from), listed)
            .flex_1()
            .children(probe)
            .hoverable_tooltip(tip(picker_tip(kind, model)))
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.open_lsp_menu(kind, window, cx)
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .pl(px(space::ITEM_X))
            .child(
                div()
                    .flex_none()
                    .w(px(NAME_WIDTH))
                    .truncate()
                    .text_color(p.text_strong)
                    .child(short_name(kind)),
            )
            .child(picker)
            .child(
                div()
                    .flex_none()
                    .w(px(STATUS_WIDTH))
                    .truncate()
                    .text_color(p.text_dim)
                    .child(status.map_or_else(|| IDLE.to_owned(), word)),
            )
            .into_any_element()
    }
}
