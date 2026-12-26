use gpui::{
    App, Context, Div, FocusHandle, KeyBinding, ListOffset, Pixels, actions, prelude::*, px,
};
use ui_kit_gpui::text_field::Cancel;

use crate::ui::pane::Pane;

const KEY_CONTEXT: &str = "HarnessSubAgent";
const STEP: f32 = 40.0;

actions!(
    harness_sub_agent,
    [LineUp, LineDown, PageUp, PageDown, ToStart, ToEnd]
);

pub fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, context),
        KeyBinding::new("up", LineUp, context),
        KeyBinding::new("down", LineDown, context),
        KeyBinding::new("pageup", PageUp, context),
        KeyBinding::new("pagedown", PageDown, context),
        KeyBinding::new("home", ToStart, context),
        KeyBinding::new("end", ToEnd, context),
    ]);
}

pub(super) fn with_keys(root: Div, focus: &FocusHandle, cx: &mut Context<Pane>) -> Div {
    root.key_context(KEY_CONTEXT)
        .track_focus(focus)
        .on_action(cx.listener(|pane, _: &Cancel, window, cx| {
            pane.back_to_thread(None, window, cx);
        }))
        .on_action(cx.listener(|pane, _: &LineUp, _, cx| pane.scroll_run(px(-STEP), cx)))
        .on_action(cx.listener(|pane, _: &LineDown, _, cx| pane.scroll_run(px(STEP), cx)))
        .on_action(cx.listener(|pane, _: &PageUp, _, cx| pane.turn_page(-1.0, cx)))
        .on_action(cx.listener(|pane, _: &PageDown, _, cx| pane.turn_page(1.0, cx)))
        .on_action(cx.listener(|pane, _: &ToStart, _, cx| {
            let start = ListOffset {
                item_ix: 0,
                offset_in_item: px(0.0),
            };
            pane.drawn_conversation().list.scroll_to(start);
            cx.notify();
        }))
        .on_action(cx.listener(|pane, _: &ToEnd, _, cx| {
            pane.drawn_conversation().follow_end();
            cx.notify();
        }))
}

impl Pane {
    fn turn_page(&mut self, by: f32, cx: &mut Context<Self>) {
        let height = self.drawn_conversation().height();
        let page = (height.unwrap_or_default() - px(STEP)).max(px(STEP));
        self.scroll_run(page * by, cx);
    }

    fn scroll_run(&mut self, by: Pixels, cx: &mut Context<Self>) {
        self.drawn_conversation().list.scroll_by(by);
        cx.notify();
    }
}
