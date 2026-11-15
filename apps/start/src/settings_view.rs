use gpui::{ClickEvent, Context, Div, IntoElement, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{STRONG, palette, radius, space, text};
use ui_kit_gpui::widgets::{button, quiet_button};

use crate::command_dialog::{self, delete_command};
use crate::command_dialog_kind::describe;
use crate::settings::{Settings, Shared};

const PAGE_PAD: f32 = 24.0;
const PAGE_MAX: f32 = 760.0;
const SECTION_GAP: f32 = 28.0;
const ROW_HEIGHT: f32 = 34.0;
const NAME_W: f32 = 160.0;
const KIND_W: f32 = 80.0;
const CELL_PAD: f32 = 12.0;

pub fn section(title: &str, action: Option<gpui::Stateful<Div>>) -> Div {
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .mb(px(10.0))
        .child(
            div()
                .text_size(px(text::SECTION))
                .font_weight(STRONG)
                .text_color(palette().text_strong)
                .child(SharedString::from(title.to_owned())),
        )
        .children(action);
    div().flex().flex_col().child(head)
}

pub fn card() -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line)
        .bg(p.panel)
        .overflow_hidden()
}

fn line(label: impl Into<SharedString>) -> Div {
    div().text_color(palette().text_dim).child(label.into())
}

fn cells(name: Div, kind: Div, target: Div, actions: Div) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(ROW_HEIGHT))
        .px(px(CELL_PAD))
        .gap(px(CELL_PAD))
        .child(name.flex_none().w(px(NAME_W)).min_w_0().truncate())
        .child(kind.flex_none().w(px(KIND_W)))
        .child(target.flex_1().min_w_0().truncate())
        .child(actions.flex_none().flex().gap(px(space::ITEM_X * 2.0)))
}

impl Settings {
    pub fn page(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .w_full()
            .max_w(px(PAGE_MAX))
            .p(px(PAGE_PAD))
            .child(self.commands_section(cx))
            .child(self.appearance_section(cx))
            .child(self.hotkey_section(cx))
            .child(self.index_section(cx))
            .child(self.quit_section(cx))
    }

    fn commands_section(&self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let add = button("settings-add", "Add command...", true).on_click(cx.listener(
            |s: &mut Settings, _: &ClickEvent, window, cx| {
                command_dialog::open(s, None, window, cx)
            },
        ));
        let header = cells(
            line("Name"),
            line("Kind"),
            line("Target"),
            div().w(px(92.0)),
        )
        .text_size(px(text::SMALL))
        .border_b_1()
        .border_color(p.line);
        let mut list = card().child(header);
        let commands = self.store.read(cx).commands.clone();
        if commands.is_empty() {
            list = list.child(
                div()
                    .px(px(CELL_PAD))
                    .py(px(12.0))
                    .text_color(p.text_dim)
                    .child("No commands yet. Add one to run a URL, a program or a shell line from the launcher."),
            );
        }
        for (i, command) in commands.iter().enumerate() {
            let (kind, target) = describe(&command.target);
            let (for_edit, for_delete) = (command.clone(), command.clone());
            let edit = quiet_button(("settings-edit", i), "Edit...", true).on_click(cx.listener(
                move |s: &mut Settings, _: &ClickEvent, window, cx| {
                    command_dialog::open(s, Some(for_edit.clone()), window, cx)
                },
            ));
            let delete = quiet_button(("settings-delete", i), "Delete", true).on_click(
                cx.listener(move |s: &mut Settings, _: &ClickEvent, _, cx| {
                    if let Some(result) = delete_command(&s.store, &for_delete, cx) {
                        s.note = result.err().map(|e| format!("Not saved: {e}").into());
                    }
                    cx.notify();
                }),
            );
            let row = cells(
                div().text_color(p.text_strong).child(command.name.clone()),
                line(kind.label()),
                div().child(target),
                div().child(edit).child(delete),
            )
            .when(i > 0, |r| r.border_t_1().border_color(p.line));
            list = list.child(row);
        }
        section("Commands", Some(add))
            .children(
                self.note
                    .clone()
                    .map(|n| div().mb(px(8.0)).text_color(p.danger_text).child(n)),
            )
            .child(list)
    }

    fn hotkey_section(&self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let error = cx
            .try_global::<Shared>()
            .and_then(|s| s.hotkey_error.clone());
        let keycap = div()
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(radius::BUTTON))
            .border_1()
            .border_color(p.line)
            .bg(p.raised)
            .text_color(p.text_strong)
            .child("Alt+Space");
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT + 8.0))
            .child(div().child("Show the launcher"))
            .child(keycap);
        let note = error.map(|e| {
            div()
                .px(px(CELL_PAD))
                .pb(px(10.0))
                .text_color(p.danger_text)
                .child(format!("{e} Start this app again to open Settings."))
        });
        section("Hotkey", None).child(card().child(row).children(note))
    }

    fn index_section(&self, cx: &mut Context<Self>) -> Div {
        let (count, scanning) = self
            .launcher
            .as_ref()
            .map(|l| l.read(cx))
            .map_or((0, false), |l| (l.apps.len(), l.scanning));
        let status = match (scanning, count) {
            (true, _) => "Indexing apps...".to_owned(),
            (false, 1) => "1 app indexed from the Start menu.".to_owned(),
            (false, n) => format!("{n} apps indexed from the Start menu."),
        };
        let rescan = button("settings-rescan", "Rescan", !scanning).on_click(cx.listener(
            |s: &mut Settings, _: &ClickEvent, _, cx| {
                if let Some(l) = &s.launcher {
                    l.update(cx, |l, cx| l.rescan(cx));
                }
                crate::icons::reset(cx);
                cx.notify();
            },
        ));
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT + 8.0))
            .child(div().child(status))
            .child(rescan);
        section("Apps index", None).child(card().child(row))
    }

    fn quit_section(&self, cx: &mut Context<Self>) -> Div {
        let quit = button("settings-quit", "Quit Start", true)
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit()));
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(CELL_PAD))
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT + 8.0))
            .child(line(
                "Start keeps running in the background so the hotkey works.",
            ))
            .child(quit);
        section("Start", None).child(card().child(row))
    }
}
