use gpui::{
    AnyElement, ClickEvent, Context, Div, MouseButton, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::dialog::{
    actions, backdrop, body, checkbox, confirm_panel, fade_in, radio, subtitle,
};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{button, primary_button};

use crate::group_dialog::Stop;
use crate::groups::Field;
use crate::keys::{
    CONFIRM_CONTEXT, CONTROL_CONTEXT, DIALOG_CONTEXT, DialogActivate, DialogCancel, DialogLeft,
    DialogRight, FocusNext, FocusPrevious,
};
use crate::shell::Shell;

const LABEL_GAP: f32 = 12.0;
const LABEL_PAD: f32 = 4.0;
const RADIO_GAP: f32 = 16.0;

fn label(text: &'static str) -> Div {
    div()
        .mt(px(LABEL_GAP))
        .mb(px(LABEL_PAD))
        .text_color(palette().text_strong)
        .child(text)
}

pub fn ring(el: Stateful<Div>, on: bool) -> Stateful<Div> {
    if on {
        el.border_color(palette().line_strong)
    } else {
        el
    }
}

impl Shell {
    pub fn group_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let now = self.clock();
        let d = self.dialog.as_mut()?;
        let alpha = fade_in(&mut d.opened, true, now, window);
        let d = self.dialog.as_ref()?;
        let check = self.check_group_dialog(d, cx);
        let p = palette();
        let stop = d.current_stop(window, cx);
        let at = |s: Stop| stop == s;
        let radios = Field::ALL.into_iter().map(|field| {
            let el = radio(
                format!("match-{}", field.key()),
                field.label(),
                d.field == field,
            );
            ring(el, at(Stop::Match) && d.field == field)
                .debug_selector(move || format!("match-{}", field.key()))
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    if let Some(d) = shell.dialog.as_mut() {
                        d.field = field;
                    }
                    shell.set_dialog_stop(Stop::Match, window, cx);
                }))
        });
        let case = ring(
            checkbox("case-sensitive", "Case sensitive", d.case_sensitive),
            at(Stop::Case),
        )
        .mt(px(LABEL_GAP))
        .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
            if let Some(d) = shell.dialog.as_mut() {
                d.case_sensitive = !d.case_sensitive;
            }
            shell.set_dialog_stop(Stop::Case, window, cx);
        }));
        let (title, primary) = match d.editing {
            Some(_) => ("Edit group", "Save group"),
            None => ("New group", "Create group"),
        };
        let cancel = ring(button("group-cancel", "Cancel", true), at(Stop::Cancel)).on_click(
            cx.listener(|shell, _: &ClickEvent, window, cx| shell.close_group_dialog(window, cx)),
        );
        let confirm = ring(
            primary_button("group-confirm", primary, p.accent, check.can_confirm),
            at(Stop::Confirm),
        )
        .debug_selector(|| "group-confirm".into())
        .on_click(
            cx.listener(|shell, _: &ClickEvent, window, cx| shell.confirm_group_dialog(window, cx)),
        );
        let control = div()
            .track_focus(&d.control)
            .key_context(CONTROL_CONTEXT)
            .on_action(cx.listener(|shell, _: &DialogActivate, window, cx| {
                shell.activate_dialog_stop(window, cx)
            }))
            .on_action(cx.listener(|shell, _: &DialogLeft, _, cx| shell.step_dialog_field(-1, cx)))
            .on_action(cx.listener(|shell, _: &DialogRight, _, cx| shell.step_dialog_field(1, cx)));
        let content = div()
            .flex()
            .flex_col()
            .child(control)
            .child(label("Name"))
            .child(d.name.clone())
            .children(check.name_error.map(|e| div().mt(px(LABEL_PAD)).text_color(p.danger_text).child(e)))
            .child(label("Match"))
            .child(div().flex().gap(px(RADIO_GAP)).children(radios))
            .child(label("Pattern"))
            .child(d.pattern.clone())
            .child(
                div()
                    .mt(px(LABEL_PAD))
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child("Regular expression, matched anywhere in the field. No look-around or backreferences."),
            )
            .child(div().mt(px(LABEL_PAD)).text_color(check.result_color).child(check.result))
            .child(case);
        let panel = focus_home(confirm_panel("group-dialog", title), &d.control)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(body("group-dialog-body", &d.body_scroll, content))
            .child(actions().child(cancel).child(confirm));
        let el = backdrop("group-dialog-backdrop", alpha, panel)
            .key_context(DIALOG_CONTEXT)
            .on_action(cx.listener(|shell, _: &FocusNext, window, cx| {
                shell.step_dialog_focus(1, window, cx)
            }))
            .on_action(cx.listener(|shell, _: &FocusPrevious, window, cx| {
                shell.step_dialog_focus(-1, window, cx)
            }))
            .on_action(cx.listener(|shell, _: &DialogCancel, window, cx| {
                shell.close_group_dialog(window, cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|shell, _, window, cx| shell.close_group_dialog(window, cx)),
            );
        Some(el.into_any_element())
    }

    pub fn delete_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let now = self.clock();
        let c = self.confirm.as_mut()?;
        let alpha = fade_in(&mut c.opened, true, now, window);
        let c = self.confirm.as_ref()?;
        let name = self.model.group(c.id)?.def.name.clone();
        let p = palette();
        let cancel = ring(button("delete-cancel", "Cancel", true), !c.on_delete).on_click(
            cx.listener(|shell, _: &ClickEvent, window, cx| shell.close_delete(window, cx)),
        );
        let delete = ring(
            primary_button("delete-confirm", "Delete group", p.danger, true),
            c.on_delete,
        )
        .debug_selector(|| "delete-confirm".into())
        .on_click(
            cx.listener(|shell, _: &ClickEvent, window, cx| shell.confirm_delete(window, cx)),
        );
        let panel = confirm_panel("delete-group", format!("Delete the group {name}?"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(subtitle(
                "The processes keep running. Only the pinned group is removed.",
            ))
            .child(actions().child(cancel).child(delete));
        let flip = |shell: &mut Shell, cx: &mut Context<Shell>| {
            if let Some(c) = shell.confirm.as_mut() {
                c.on_delete = !c.on_delete;
            }
            cx.notify();
        };
        let el = backdrop("delete-backdrop", alpha, panel)
            .key_context(CONFIRM_CONTEXT)
            .track_focus(&c.focus)
            .on_action(
                cx.listener(|shell, _: &DialogCancel, window, cx| shell.close_delete(window, cx)),
            )
            .on_action(cx.listener(move |shell, _: &FocusNext, _, cx| flip(shell, cx)))
            .on_action(cx.listener(move |shell, _: &FocusPrevious, _, cx| flip(shell, cx)))
            .on_action(cx.listener(|shell, _: &DialogActivate, window, cx| {
                if shell.confirm.as_ref().is_some_and(|c| c.on_delete) {
                    shell.confirm_delete(window, cx);
                } else {
                    shell.close_delete(window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|shell, _, window, cx| shell.close_delete(window, cx)),
            );
        Some(el.into_any_element())
    }
}
