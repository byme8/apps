use gpui::{AnyElement, ClickEvent, Context, MouseButton, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::{
    actions, backdrop, body, checkbox, confirm_panel, fade_in, item_list_rows_scrolled, subtitle,
    warning,
};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, primary_button};

use crate::end_actions::EndStop;
use crate::group_dialog_view::ring;
use crate::keys::{CONFIRM_CONTEXT, DialogActivate, DialogCancel, FocusNext, FocusPrevious};
use crate::shell::Shell;

const LIST_ROWS: usize = 8;
const CURSOR_KEPT: &str = "The outlined row is not selected and is not ended.";
const CRITICAL_LEAD: &str = "Ending these can make Windows stop working or restart:";
const ACKNOWLEDGE: &str = "I understand Windows may stop working";
const CLOSES_SELF: &str = "This also closes Task Manager.";
const LINE_GAP: f32 = 8.0;

impl Shell {
    pub fn end_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let now = self.clock();
        let c = self.ending.as_mut()?;
        let alpha = fade_in(&mut c.opened, true, now, window);
        let c = self.ending.as_ref()?;
        let p = palette();
        let lost = if c.targets.len() == 1 {
            "Unsaved work in this process is lost."
        } else {
            "Unsaved work in these processes is lost."
        };
        let items = c
            .targets
            .iter()
            .map(|t| (t.name.to_string(), t.id.pid.to_string()));
        let hidden = c
            .hidden
            .clone()
            .map(|line| subtitle(line).text_color(p.danger_text));
        let cursor = c.cursor_kept.then(|| subtitle(CURSOR_KEPT));
        let critical: Vec<String> = c
            .targets
            .iter()
            .filter(|t| t.critical)
            .map(|t| format!("{} (PID {})", t.name, t.id.pid))
            .collect();
        let needs_ack = !critical.is_empty();
        let at = |s: EndStop| c.stop == s;
        let ack = needs_ack.then(|| {
            ring(
                checkbox("end-ack", ACKNOWLEDGE, c.acknowledged),
                at(EndStop::Ack),
            )
            .mt(px(LINE_GAP))
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| {
                if let Some(c) = shell.ending.as_mut() {
                    c.acknowledged = !c.acknowledged;
                    c.stop = EndStop::Ack;
                }
                cx.notify();
            }))
        });
        let closes_self = c.includes_self().then(|| {
            div()
                .mt(px(LINE_GAP))
                .text_color(p.text_dim)
                .child(CLOSES_SELF)
        });
        let cancel = ring(button("end-cancel", "Cancel", true), at(EndStop::Cancel))
            .debug_selector(|| "end-cancel".into())
            .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| shell.close_end(window, cx)));
        let confirm = ring(
            primary_button("end-confirm", c.kind.action(), p.danger, c.can_confirm()),
            at(EndStop::Action),
        )
        .debug_selector(|| "end-confirm".into())
        .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| shell.confirm_end(window, cx)));
        let content = div()
            .flex()
            .flex_col()
            .child(subtitle(lost))
            .children(hidden)
            .children(cursor)
            .child(item_list_rows_scrolled(
                "end-items",
                items,
                LIST_ROWS,
                &c.scroll,
            ))
            .children(needs_ack.then(|| warning(CRITICAL_LEAD, critical)))
            .children(ack)
            .children(closes_self);
        let panel = confirm_panel("end-process", c.title.clone())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(body("end-dialog-body", &c.body_scroll, content))
            .child(actions().child(cancel).child(confirm));
        let step = |delta: isize| {
            move |shell: &mut Shell, cx: &mut Context<Shell>| {
                if let Some(c) = shell.ending.as_mut() {
                    c.step(delta);
                }
                cx.notify();
            }
        };
        let (next, previous) = (step(1), step(-1));
        let el = backdrop("end-backdrop", alpha, panel)
            .key_context(CONFIRM_CONTEXT)
            .track_focus(&c.focus)
            .on_action(
                cx.listener(|shell, _: &DialogCancel, window, cx| shell.close_end(window, cx)),
            )
            .on_action(cx.listener(move |shell, _: &FocusNext, _, cx| next(shell, cx)))
            .on_action(cx.listener(move |shell, _: &FocusPrevious, _, cx| previous(shell, cx)))
            .on_action(cx.listener(|shell, _: &DialogActivate, window, cx| {
                shell.activate_end_stop(window, cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|shell, _, window, cx| shell.close_end(window, cx)),
            );
        Some(el.into_any_element())
    }
}
