use std::path::Path;

use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::dialog::{actions, confirm_panel, subtitle};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, primary_button, tip};

use super::dialogs::{Dialog, body as dialog_body, inset, row};
use super::shell::Shell;
use crate::git::flow::{self, Flow};
use crate::git::flow_plan;
use crate::git::refs::Refs;

#[derive(Clone, Default)]
pub struct FlowState {
    pub file: Option<Result<Option<Flow>, String>>,
    pub behind: Vec<(String, String, u32)>,
    pub locals: Vec<String>,
}

impl FlowState {
    pub fn read(root: &Path, refs: &Refs) -> Self {
        let locals: Vec<String> = refs.locals.iter().map(|r| r.name.clone()).collect();
        let file = flow::load(root);
        let behind = match &file {
            Ok(Some(f)) => flow::behind(root, f, &locals),
            _ => Vec::new(),
        };
        FlowState {
            file: Some(file),
            behind,
            locals,
        }
    }

    pub fn flow(&self) -> Option<&Flow> {
        match &self.file {
            Some(Ok(Some(f))) => Some(f),
            _ => None,
        }
    }

    pub fn order(&self) -> Vec<String> {
        self.flow()
            .map(|f| flow_plan::order(f, &self.locals))
            .unwrap_or_default()
    }

    pub fn behind_of(&self, branch: &str) -> Option<(String, u32)> {
        self.behind
            .iter()
            .find(|b| b.0 == branch)
            .map(|b| (b.1.clone(), b.2))
    }
}

fn edge_rows(flow: &Flow) -> Vec<AnyElement> {
    let p = palette();
    flow.edges()
        .into_iter()
        .map(|e| {
            let kind = if e.auto { "propagates" } else { "manual merge" };
            row()
                .justify_between()
                .gap(px(space::ITEM_X))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(format!("{} → {}", e.from, e.to)),
                )
                .child(div().flex_none().text_color(p.text_dim).child(kind))
                .into_any_element()
        })
        .collect()
}

impl Shell {
    pub fn open_flow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chrome.picker = None;
        self.ask(Dialog::Flow, window, cx);
    }

    pub fn create_flow_file(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        match flow::create(&repo, &self.flow.locals) {
            Ok(_) => self.ops.note = Some((format!("Created {}.", flow::FILE_NAME), false)),
            Err(e) => self.ops.note = Some((e, true)),
        }
        self.refresh(cx);
        cx.notify();
    }

    fn edit_flow_file(&mut self, cx: &mut Context<Self>) {
        if let Some(repo) = &self.repo {
            cx.open_with_system(&flow::path(repo));
        }
    }

    pub fn flow_accept(&mut self, cx: &mut Context<Self>) {
        match &self.flow.file {
            Some(Ok(Some(_)) | Err(_)) => self.edit_flow_file(cx),
            Some(Ok(None)) => self.create_flow_file(cx),
            None => {}
        }
    }

    pub fn flow_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let file = self.flow.file.clone();
        let exists = matches!(file, Some(Ok(Some(_))) | Some(Err(_)));
        let body = match &file {
            None => dialog_body(empty_note("Reading the branch flow...")),
            Some(Err(e)) => dialog_body(div().text_color(p.danger_text).child(e.clone())),
            Some(Ok(None)) => dialog_body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .child(empty_note(format!("This repository has no {}.", flow::FILE_NAME)))
                    .child(subtitle(
                        "Create one from the branches found here, then edit it to match your release process.",
                    )),
            ),
            Some(Ok(Some(f))) if f.edges().is_empty() => {
                dialog_body(empty_note("The file lists no merges."))
            }
            Some(Ok(Some(f))) => inset("flow-edges", &self.chrome.dialog.scroll, edge_rows(f)),
        };
        let main = if exists {
            primary_button("flow-edit", "Edit file", p.accent, true)
                .hoverable_tooltip(tip("Open the file in its default app"))
                .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.edit_flow_file(cx)))
        } else {
            primary_button(
                "flow-create",
                format!("Create {}", flow::FILE_NAME),
                p.accent,
                file.is_some(),
            )
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.create_flow_file(cx)))
        };
        confirm_panel("flow-dialog", "Branch flow")
            .child(subtitle(format!(
                "Read from {} at the repository root. Propagate follows the \"propagates\" merges; manual merges appear in the branch menu.",
                flow::FILE_NAME
            )))
            .child(body)
            .child(
                actions()
                    .child(
                        button("flow-reload", "Reload", file.is_some())
                            .hoverable_tooltip(tip("Read the file again"))
                            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.refresh(cx))),
                    )
                    .child(div().flex_1())
                    .child(button("flow-close", "Close", true).on_click(cx.listener(
                        |shell, _: &ClickEvent, window, cx| {
                            shell.close_overlay(window, cx);
                        },
                    )))
                    .child(main),
            )
    }
}
