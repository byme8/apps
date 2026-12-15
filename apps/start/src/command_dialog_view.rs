use gpui::{
    AnyElement, ClickEvent, Context, Div, Focusable, SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::dialog::{
    SelectRadio, actions, backdrop, confirm_panel, fade_in, on_select, radio, radio_group,
};
use ui_kit_gpui::dialog_focus::{DialogAccept, DialogCancel};
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::{button, primary_button};

use crate::command_dialog::{self, CommandHost};
use crate::command_dialog_kind::{CommandKind, DISPLAY_HINT};

const WIDTH: f32 = 460.0;
const FIELD_GAP: f32 = 12.0;

fn hint(line: &'static str) -> Div {
    div()
        .mt(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child(line)
}

fn caption(label: impl Into<SharedString>) -> Div {
    div()
        .mb(px(4.0))
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child(label.into())
}

pub fn render<H: CommandHost>(
    host: &mut H,
    window: &mut Window,
    cx: &mut Context<H>,
) -> Option<AnyElement> {
    let now = host.clock();
    let slot = host.slot();
    let alpha = fade_in(&mut slot.opened, slot.dialog.is_some(), now, window);
    let d = slot.dialog.as_ref()?;
    if !slot.focus.is_open() {
        let first = d.name.focus_handle(cx);
        cx.defer_in(window, move |h: &mut H, window, cx| {
            h.slot().focus.open(Some(&first), window, cx)
        });
    }
    let p = palette();
    let title = if d.editing.is_some() {
        "Edit command"
    } else {
        "Create command"
    };
    let mut kinds = radio_group("command-kind", "Kind").flex().gap(px(16.0));
    for kind in CommandKind::ALL {
        let choice = radio(format!("kind-{}", kind.id()), kind.label(), kind == d.kind);
        kinds = kinds.child(on_select(
            choice,
            cx.listener(move |h: &mut H, _: &SelectRadio, _, cx| {
                command_dialog::set_kind(h, kind, cx)
            }),
        ));
    }
    let save_label = if d.editing.is_some() {
        "Save"
    } else {
        "Create"
    };
    let buttons = actions()
        .child(
            button("command-cancel", "Cancel", true).on_click(cx.listener(
                |h: &mut H, _: &ClickEvent, window, cx| command_dialog::close(h, window, cx),
            )),
        )
        .child(
            primary_button("command-save", save_label, p.accent, true).on_click(cx.listener(
                |h: &mut H, _: &ClickEvent, window, cx| command_dialog::save(h, window, cx),
            )),
        );
    let body = div()
        .mt(px(FIELD_GAP + 4.0))
        .flex()
        .flex_col()
        .gap(px(FIELD_GAP))
        .child(div().child(caption("Name")).child(d.name.clone()))
        .child(div().child(caption("Kind")).child(kinds))
        .child(
            div()
                .child(caption(d.kind.target_label()))
                .child(d.target.clone())
                .child(hint(d.kind.hint())),
        )
        .when(d.kind == CommandKind::Status, |body| {
            body.child(
                div()
                    .child(caption("Display"))
                    .child(d.display.clone())
                    .child(hint(DISPLAY_HINT)),
            )
        })
        .children(
            d.error
                .clone()
                .map(|e| div().text_color(p.danger_text).child(e)),
        );
    let panel = confirm_panel("command-dialog", title)
        .w(px(WIDTH + 2.0 * space::DIALOG_PAD))
        .child(body)
        .child(buttons);
    let shade = backdrop("command-backdrop", alpha, panel).on_click(
        cx.listener(|h: &mut H, _: &ClickEvent, window, cx| command_dialog::close(h, window, cx)),
    );
    let accept =
        cx.listener(|h: &mut H, _: &DialogAccept, window, cx| command_dialog::save(h, window, cx));
    let cancel =
        cx.listener(|h: &mut H, _: &DialogCancel, window, cx| command_dialog::close(h, window, cx));
    Some(
        host.slot()
            .focus
            .scope_with_default(shade, accept, cancel)
            .into_any_element(),
    )
}
