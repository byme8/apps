use gpui::{Action, App, Context, Div, Entity, KeyBinding, Stateful, Window, actions, prelude::*};

use super::view::TabBar;

actions!(
    harness_tabs,
    [
        CloseTab,
        NextUsedTab,
        PreviousUsedTab,
        NextTab,
        PreviousTab,
        OpenTabMenu
    ]
);

pub fn bind_keys(cx: &mut App) {
    let [close, menu] = if cfg!(target_os = "macos") {
        ["cmd-w", "cmd-shift-m"]
    } else {
        ["ctrl-w", "ctrl-shift-m"]
    };
    cx.bind_keys([
        KeyBinding::new(close, CloseTab, None),
        KeyBinding::new(menu, OpenTabMenu, None),
        KeyBinding::new("ctrl-tab", NextUsedTab, None),
        KeyBinding::new("ctrl-shift-tab", PreviousUsedTab, None),
        KeyBinding::new("ctrl-pagedown", NextTab, None),
        KeyBinding::new("ctrl-pageup", PreviousTab, None),
    ]);
}

fn on<A: Action>(
    root: Stateful<Div>,
    bar: &Entity<TabBar>,
    live: bool,
    run: fn(&mut TabBar, &mut Window, &mut Context<TabBar>),
) -> Stateful<Div> {
    let bar = bar.clone();
    root.on_action(move |_: &A, window, cx| {
        if live && !bar.read(cx).tabs().list().is_empty() {
            bar.update(cx, |bar, cx| run(bar, window, cx));
        } else {
            cx.propagate();
        }
    })
}

pub fn with_keys(root: Stateful<Div>, bar: &Entity<TabBar>, live: bool) -> Stateful<Div> {
    let root = on::<CloseTab>(root, bar, live, |bar, _, cx| bar.close_active(cx));
    let root = on::<OpenTabMenu>(root, bar, live, TabBar::open_active_menu);
    let root = on::<NextUsedTab>(root, bar, live, |bar, _, cx| bar.step(true, true, cx));
    let root = on::<PreviousUsedTab>(root, bar, live, |bar, _, cx| bar.step(true, false, cx));
    let root = on::<NextTab>(root, bar, live, |bar, _, cx| bar.step(false, true, cx));
    on::<PreviousTab>(root, bar, live, |bar, _, cx| bar.step(false, false, cx))
}
