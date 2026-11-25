use gpui::{App, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dialog::{SelectRadio, on_select, radio, radio_group};
use ui_kit_gpui::theme::palette;

use crate::command_dialog::edit_store;
use crate::settings::{Settings, Shared};
use crate::settings_view::{card, section};
use crate::trigger::Trigger;

const CHOICE_GAP: f32 = 16.0;
const ROW_HEIGHT: f32 = 42.0;
const CELL_PAD: f32 = 12.0;

impl Settings {
    pub fn hotkey_section(&self, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let chosen = self.store.read(cx).trigger;
        let shared = cx.try_global::<Shared>();
        let error = shared.and_then(|s| s.hotkey_error.clone());
        let changeable = shared.is_some_and(|s| s.hotkey.is_some());
        let mut choices = radio_group("settings-hotkey", "Hotkey")
            .flex()
            .gap(px(CHOICE_GAP));
        for trigger in Trigger::ALL {
            let name = trigger.label();
            let choice = radio(format!("hotkey-{name}"), name, chosen == trigger);
            choices = choices.child(on_select(
                choice,
                cx.listener(move |s: &mut Settings, _: &SelectRadio, _, cx| {
                    s.note = choose(s, trigger, cx)
                        .err()
                        .map(|e| format!("Not saved: {e}").into());
                    cx.notify();
                }),
            ));
        }
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(CELL_PAD))
            .px(px(CELL_PAD))
            .h(px(ROW_HEIGHT))
            .child(div().min_w_0().truncate().child("Show the launcher"))
            .child(choices.when(!changeable, |c| {
                c.opacity(ui_kit_gpui::theme::DISABLED_ALPHA)
            }));
        let hint = (chosen == Trigger::WinKey).then(|| {
            div()
                .px(px(CELL_PAD))
                .pb(px(10.0))
                .text_color(p.text_dim)
                .child(if cfg!(target_os = "macos") {
                    "Spotlight uses Command+Space. Turn its shortcut off in System Settings, Keyboard, Keyboard Shortcuts, Spotlight, or Spotlight opens instead of Start."
                } else {
                    "The Windows key alone opens Start instead of the Windows Start menu, which stays on Ctrl+Esc. Shortcuts such as Win+E work as before."
                })
        });
        let note = error.map(|e| {
            div()
                .px(px(CELL_PAD))
                .pb(px(10.0))
                .text_color(p.danger_text)
                .child(e)
        });
        section("Hotkey", None).child(card().child(row).children(hint).children(note))
    }
}

fn choose(s: &Settings, trigger: Trigger, cx: &mut App) -> Result<(), String> {
    let Some(hotkey) = cx.try_global::<Shared>().and_then(|s| s.hotkey.as_ref()) else {
        return Ok(());
    };
    let switched = hotkey.switch_to(trigger);
    cx.global_mut::<Shared>().hotkey_error = switched.clone().err().map(Into::into);
    switched?;
    edit_store(&s.store, cx, |store| {
        store.trigger = trigger;
        store.save()
    })
}
