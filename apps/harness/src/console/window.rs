use gpui::{
    App, Bounds, Entity, KeyBinding, KeyContext, Pixels, Size, actions, point, prelude::*, px, size,
};
use ui_kit_gpui::chrome;
use ui_kit_gpui::focus::TAB_ORDER_CONTEXT;
use ui_kit_gpui::theme::space;

use super::Console;
use crate::ui::shell::Shell;

actions!(harness_console, [CloseConsole]);

pub const TITLE: &str = "Agent console";
const WIDTH: f32 = 460.0;
const MIN_WIDTH: f32 = 400.0;
const MIN_HEIGHT: f32 = 360.0;
const KEY_CONTEXT: &str = "HarnessConsole";

pub fn side_by_side(
    harness: Size<Pixels>,
    narrowest: Pixels,
    cx: &App,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let console = px(WIDTH);
    let gap = px(space::INSET_PAD);
    let wanted = size(console + gap + harness.width, harness.height);
    let both = Bounds::centered(None, wanted, cx);
    let rest = (both.size.width - console - gap).max(narrowest);
    let beside = Bounds::new(both.origin, size(console, both.size.height));
    let main = Bounds::new(
        point(both.origin.x + console + gap, both.origin.y),
        size(rest, both.size.height),
    );
    (beside, main)
}

pub fn open(shell: Entity<Shell>, bounds: Bounds<Pixels>, cx: &mut App) {
    let smallest = size(px(MIN_WIDTH), px(MIN_HEIGHT));
    let options = chrome::window_options(TITLE, bounds, smallest);
    let opened = cx.open_window(options, |window, cx| {
        cx.new(|cx| Console::new(shell, window, cx))
    });
    if let Err(problem) = opened {
        eprintln!("the agent console could not be opened: {problem}");
    }
}

pub fn bind_keys(cx: &mut App) {
    let close = if cfg!(target_os = "macos") {
        "cmd-w"
    } else {
        "ctrl-w"
    };
    cx.bind_keys([KeyBinding::new(close, CloseConsole, Some(KEY_CONTEXT))]);
}

pub fn key_context() -> KeyContext {
    let mut context = KeyContext::default();
    context.add(TAB_ORDER_CONTEXT);
    context.add(KEY_CONTEXT);
    context
}
