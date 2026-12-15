use gpui::{Context, Div, KeyBinding, Window, actions, prelude::*};

use crate::app::{Action, App, Target};
use crate::ui_nav::Pan;

actions!(
    audio,
    [
        Save, Open, NewProject, Import, ExportMix, Trim, Undo, Redo, Play, Record, Cut, Split,
        Mute, SelectUp, SelectDown, PanLeft, PanRight, PanHome, PanEnd, Escape,
    ]
);

pub const KEY_CONTEXT: &str = "Audio";

pub fn bind(cx: &mut gpui::App) {
    let ctx = Some(KEY_CONTEXT);
    // BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is
    // chosen explicitly (cmd on macOS, ctrl elsewhere).
    let mac = cfg!(target_os = "macos");
    let m = |on_mac: &'static str, elsewhere: &'static str| if mac { on_mac } else { elsewhere };
    cx.bind_keys([
        KeyBinding::new(m("cmd-s", "ctrl-s"), Save, ctx),
        KeyBinding::new(m("cmd-o", "ctrl-o"), Open, ctx),
        KeyBinding::new(m("cmd-n", "ctrl-n"), NewProject, ctx),
        KeyBinding::new(m("cmd-i", "ctrl-i"), Import, ctx),
        KeyBinding::new(m("cmd-e", "ctrl-e"), ExportMix, ctx),
        KeyBinding::new(m("cmd-t", "ctrl-t"), Trim, ctx),
        KeyBinding::new(m("cmd-z", "ctrl-z"), Undo, ctx),
        KeyBinding::new(m("cmd-shift-z", "ctrl-shift-z"), Redo, ctx),
        KeyBinding::new(m("cmd-y", "ctrl-y"), Redo, ctx),
        KeyBinding::new("space", Play, ctx),
        KeyBinding::new("r", Record, ctx),
        KeyBinding::new("delete", Cut, ctx),
        KeyBinding::new("s", Split, ctx),
        KeyBinding::new("m", Mute, ctx),
        KeyBinding::new("up", SelectUp, ctx),
        KeyBinding::new("down", SelectDown, ctx),
        KeyBinding::new("left", PanLeft, ctx),
        KeyBinding::new("right", PanRight, ctx),
        KeyBinding::new("home", PanHome, ctx),
        KeyBinding::new("end", PanEnd, ctx),
        KeyBinding::new("escape", Escape, ctx),
    ]);
}

impl App {
    pub fn keys_blocked(&self, window: &Window) -> bool {
        self.dialog.is_some() || !self.ui.focus.is_focused(window)
    }

    fn key(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>),
    ) {
        if self.keys_blocked(window) {
            cx.propagate();
            return;
        }
        f(self, window, cx);
        cx.notify();
    }

    fn key_action(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        self.key(window, cx, |app, window, cx| app.apply(action, window, cx));
    }

    fn select_by(&mut self, by: isize) {
        let ids: Vec<u64> = self.project.ordered().iter().map(|t| t.id).collect();
        if ids.is_empty() {
            return;
        }
        let at = self.selected.and_then(|s| ids.iter().position(|&x| x == s));
        let next = at.map_or(0, |a| {
            (a as isize + by).clamp(0, ids.len() as isize - 1) as usize
        });
        self.select(ids[next]);
    }

    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = None;
        if self.dialog.is_some() {
            self.close_dialog(window, cx);
        }
        cx.notify();
    }
}

pub fn listen(root: Div, cx: &mut Context<App>) -> Div {
    macro_rules! on {
        ($root:expr, $cx:ident, $key:ty, $action:expr) => {
            $root.on_action(
                $cx.listener(|app, _: &$key, window, cx| app.key_action($action, window, cx)),
            )
        };
    }
    let root = on!(root, cx, Save, Action::Save);
    let root = on!(root, cx, Open, Action::Open);
    let root = on!(root, cx, NewProject, Action::New);
    let root = on!(root, cx, Import, Action::Import);
    let root = on!(root, cx, ExportMix, Action::Export(Target::Mix));
    let root = on!(root, cx, Trim, Action::Trim);
    let root = on!(root, cx, Undo, Action::Undo);
    let root = on!(root, cx, Redo, Action::Redo);
    let root = on!(root, cx, Play, Action::TogglePlay);
    let root = on!(root, cx, Record, Action::ToggleRecord);
    let root = on!(root, cx, Cut, Action::Cut);
    let root = on!(root, cx, Split, Action::Split);
    root.on_action(cx.listener(|app, _: &Mute, window, cx| {
        app.key(window, cx, |app, window, cx| {
            if let Some(id) = app.selected {
                app.apply(Action::Mute(id), window, cx);
            }
        })
    }))
    .on_action(cx.listener(|app, _: &SelectUp, window, cx| {
        app.key(window, cx, |app, _, _| app.select_by(-1))
    }))
    .on_action(cx.listener(|app, _: &SelectDown, window, cx| {
        app.key(window, cx, |app, _, _| app.select_by(1))
    }))
    .on_action(cx.listener(|app, _: &PanLeft, window, cx| {
        app.key(window, cx, |app, _, _| app.pan_key(Pan::Left))
    }))
    .on_action(cx.listener(|app, _: &PanRight, window, cx| {
        app.key(window, cx, |app, _, _| app.pan_key(Pan::Right))
    }))
    .on_action(cx.listener(|app, _: &PanHome, window, cx| {
        app.key(window, cx, |app, _, _| app.pan_key(Pan::Home))
    }))
    .on_action(cx.listener(|app, _: &PanEnd, window, cx| {
        app.key(window, cx, |app, _, _| app.pan_key(Pan::End))
    }))
    .on_action(cx.listener(|app, _: &Escape, window, cx| app.escape(window, cx)))
}
