use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, ClickEvent, Context, Div, ElementId, FocusHandle, Focusable, ScrollHandle, Window,
    div, prelude::*, px,
};
use ui_kit_gpui::dialog::{
    self, LIST_MAX_HEIGHT, LIST_ROW_HEIGHT, backdrop, fade_in, popover_layer,
};
use ui_kit_gpui::dialog_focus::{DialogAccept, DialogCancel, DialogFocus};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, radius, space};

use super::ask_agent::AskAgent;
use super::cleanup::Cleanup;
use super::files_new::NewItem;
use super::history_restore::Restore;
use super::lsp_scope::LspPopover;
use super::ops_ui::OpAction;
use super::propagate::Propagate;
use super::shell::Shell;

pub const BODY_GAP: f32 = 12.0;

pub enum Dialog {
    Confirm {
        title: String,
        body: String,
        confirm: String,
        danger: bool,
        action: OpAction,
    },
    Conflict(Vec<String>),
    ResetHistory(PathBuf),
    Restore(Restore),
    Cleanup(Cleanup),
    Flow,
    Propagate(Propagate),
    Agent(AskAgent),
    Lsp(LspPopover),
    NewItem(NewItem),
    Identity(super::identity_dialog::IdentityEdit),
    CloseTab {
        key: super::tabs::TabKey,
        path: String,
        rest: Vec<super::tabs::TabKey>,
    },
}

#[derive(Default)]
pub struct DialogChrome {
    focus: Option<DialogFocus>,
    opened: Option<f64>,
    pub scroll: ScrollHandle,
}

fn now() -> f64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_secs_f64()
}

pub fn body(content: impl IntoElement) -> Div {
    div().mt(px(BODY_GAP)).child(content)
}

pub fn inset(
    id: impl Into<ElementId>,
    scroll: &ScrollHandle,
    rows: impl IntoIterator<Item = AnyElement>,
) -> Div {
    let rows = div()
        .flex()
        .flex_col()
        .px(px(space::INSET_PAD))
        .py(px(space::INSET_PAD_Y))
        .children(rows);
    dialog::body(id, scroll, rows)
        .mt(px(BODY_GAP))
        .max_h(px(LIST_MAX_HEIGHT + 2.0 * space::INSET_PAD_Y))
        .rounded(px(radius::INSET))
        .border_1()
        .border_color(palette().line)
        .bg(palette().panel)
}

pub fn row() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .min_h(px(LIST_ROW_HEIGHT))
}

impl Shell {
    pub fn ask(&mut self, dialog: Dialog, _: &mut Window, cx: &mut Context<Self>) {
        self.ops.dialog = Some(dialog);
        self.chrome.dialog.scroll = ScrollHandle::new();
        cx.notify();
    }

    pub fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let dialog = self.ops.dialog.take().is_some();
        let picker = self.chrome.picker.take().map(|p| p.opener);
        if dialog {
            self.restore_focus(window, cx);
        } else if let Some(opener) = picker.clone() {
            self.return_focus(opener, window, cx);
        }
        let picker = picker.is_some();
        if dialog || picker {
            cx.notify();
        }
        dialog || picker
    }

    fn restore_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let back = self
            .chrome
            .dialog
            .focus
            .as_mut()
            .is_some_and(|f| f.close(window, cx));
        if !back {
            window.focus(&self.focus, cx);
        }
    }

    fn dialog_focus(&mut self, cx: &mut Context<Self>) -> &mut DialogFocus {
        self.chrome
            .dialog
            .focus
            .get_or_insert_with(|| DialogFocus::new(cx))
    }

    pub fn confirm_dialog(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::Confirm { action, .. }) = self.ops.dialog.take() {
            self.run_op(action, cx);
        }
        cx.notify();
    }

    fn has_default(&self) -> bool {
        match &self.ops.dialog {
            Some(Dialog::Confirm { danger, .. }) => !danger,
            Some(Dialog::Flow | Dialog::Propagate(_)) => true,
            _ => false,
        }
    }

    pub fn cancel_focus(&self) -> Option<FocusHandle> {
        let focus = self.chrome.dialog.focus.as_ref()?;
        (!self.has_default()).then(|| focus.initial().clone())
    }

    fn accept_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || !self.has_default() {
            return;
        }
        match self.ops.dialog {
            Some(Dialog::Confirm { .. }) => self.confirm_dialog(cx),
            Some(Dialog::Flow) => self.flow_accept(cx),
            Some(Dialog::Propagate(_)) => self.propagate_accept(window, cx),
            _ => {}
        }
    }

    pub fn dialog_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.ops.dialog.is_some();
        let alpha = fade_in(&mut self.chrome.dialog.opened, open, now(), window);
        let trapped = self
            .chrome
            .dialog
            .focus
            .as_ref()
            .is_some_and(DialogFocus::is_open);
        if !open {
            if trapped {
                cx.defer_in(window, |shell, window, cx| shell.restore_focus(window, cx));
            }
            return None;
        }
        if !trapped {
            cx.defer_in(window, |shell, window, cx| {
                let target = match &shell.ops.dialog {
                    None => return,
                    Some(Dialog::Agent(a)) => Some(a.focus(cx)),
                    Some(Dialog::NewItem(n)) => Some(n.name.focus_handle(cx)),
                    Some(Dialog::Identity(d)) => Some(d.name.focus_handle(cx)),
                    Some(_) => None,
                };
                shell.dialog_focus(cx).open(target.as_ref(), window, cx);
            });
        }
        let initial = self.dialog_focus(cx).initial().clone();
        let (panel, name) = match self.ops.dialog.as_ref()? {
            Dialog::Confirm { .. }
            | Dialog::Conflict(_)
            | Dialog::ResetHistory(_)
            | Dialog::CloseTab { .. } => (self.message_panel(cx), "message"),
            Dialog::Restore(_) => (self.restore_panel(cx), "restore"),
            Dialog::Cleanup(_) => (self.cleanup_panel(cx), "cleanup"),
            Dialog::Flow => (self.flow_panel(cx), "flow"),
            Dialog::Propagate(_) => (self.propagate_panel(cx), "propagate"),
            Dialog::Agent(_) => (self.ask_agent_panel(window, cx), "ask agent"),
            Dialog::Lsp(_) => (self.lsp_panel(cx), "lsp"),
            Dialog::NewItem(_) => (self.new_item_panel(cx), "new item"),
            Dialog::Identity(_) => (self.identity_panel(cx), "identity"),
        };
        let default = self.has_default();
        let panel = panel
            .when(default, |panel| panel.track_focus(&initial))
            .on_click(|_, _, cx| cx.stop_propagation());
        let shade = match self.ops.dialog.as_ref()? {
            Dialog::Agent(a) => {
                let near = a.near;
                popover_layer("ops-backdrop", near, alpha, panel, window, cx)
            }
            Dialog::Lsp(l) => {
                let near = l.near;
                popover_layer("ops-backdrop", near, alpha, panel, window, cx)
            }
            _ => backdrop("ops-backdrop", alpha, panel),
        };
        let shade = shade.on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
            shell.close_overlay(window, cx);
        }));
        let cancel = cx.listener(|shell, _: &DialogCancel, window, cx| {
            shell.close_overlay(window, cx);
        });
        let focus = self.chrome.dialog.focus.as_ref()?;
        let scoped = if default {
            let accept =
                cx.listener(|shell, _: &DialogAccept, window, cx| shell.accept_dialog(window, cx));
            focus.scope_with_default(shade, accept, cancel)
        } else {
            focus.scope(shade, cancel)
        };
        Some(
            scoped
                .inspect_as(format!("dialog {name}"))
                .layer()
                .into_any_element(),
        )
    }
}
