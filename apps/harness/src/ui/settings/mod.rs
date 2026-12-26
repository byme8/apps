mod harnesses;
mod new_threads;

use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{
    App, Bounds, ClipboardItem, Context, Div, Entity, FocusHandle, Global, KeyBinding, KeyContext,
    ScrollHandle, Stateful, Subscription, Task, Window, WindowHandle, actions, prelude::*, px,
    size,
};
use ui_kit_gpui::chrome::{self, TitleBarState};
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, tab_order};
use ui_kit_gpui::settings_page::{self, Frame};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};
use ui_kit_gpui::{frame, glyph, inspect};

use super::shell::Shell;
use crate::harness::Harness;
use crate::server::ServerState;
use crate::server::runtime::Survey;
use new_threads::ModeMenu;

actions!(harness, [OpenSettings, CloseSettings]);

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 560.0;
const MIN_WIDTH: f32 = 480.0;
const MIN_HEIGHT: f32 = 360.0;
const TITLE: &str = "Harness Settings";
const APP_NAME: &str = "Harness";
const KEY_CONTEXT: &str = "HarnessSettings";
const COPIED_FOR: Duration = Duration::from_millis(1500);

struct OpenWindow(WindowHandle<SettingsWindow>);

impl Global for OpenWindow {}

struct Copied {
    id: String,
    _forget: Task<()>,
}

struct Seen {
    server: ServerState,
    survey: Survey,
    harnesses: Vec<Harness>,
    checking: bool,
    default_modes: BTreeMap<String, String>,
}

impl Seen {
    fn knows_harnesses(&self) -> bool {
        let answers = matches!(self.server, ServerState::Starting | ServerState::Running);
        answers && !self.harnesses.is_empty()
    }

    fn of(shell: &Shell) -> Self {
        Self {
            server: shell.server.clone(),
            survey: shell.survey.clone(),
            harnesses: shell.harnesses.clone(),
            checking: shell.checking(),
            default_modes: shell.default_modes().clone(),
        }
    }
}

pub struct SettingsWindow {
    shell: Entity<Shell>,
    seen: Seen,
    title: TitleBarState,
    focus: FocusHandle,
    scroll: ScrollHandle,
    copied: Option<Copied>,
    modes: ModeMenu,
    _subscriptions: [Subscription; 2],
}

impl SettingsWindow {
    pub fn new(shell: Entity<Shell>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            seen: Seen::of(shell.read(cx)),
            title: TitleBarState::default(),
            focus,
            scroll: ScrollHandle::new(),
            copied: None,
            modes: ModeMenu::default(),
            _subscriptions: [
                cx.observe(&shell, |settings, shell, cx| {
                    settings.seen = Seen::of(shell.read(cx));
                    cx.notify();
                }),
                frame::follow(window, cx),
            ],
            shell,
        }
    }

    #[cfg(test)]
    pub fn settled(&self, _: &App) -> bool {
        !self.seen.checking && !self.seen.harnesses.is_empty()
    }

    fn copy(&mut self, id: String, command: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(command));
        let forget = cx.spawn(async move |settings, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            let _ = settings.update(cx, |settings, cx| {
                settings.copied = None;
                cx.notify();
            });
        });
        self.copied = Some(Copied {
            id,
            _forget: forget,
        });
        cx.notify();
    }

    fn was_copied(&self, id: &str) -> bool {
        self.copied.as_ref().is_some_and(|copied| copied.id == id)
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let page = self.harnesses_page(cx);
        let parts = Frame {
            title: &self.title,
            glyph: glyph::GEAR,
            app_name: APP_NAME,
            focus: &self.focus,
            scroll: &self.scroll,
        };
        let mut context = KeyContext::default();
        context.add(TAB_ORDER_CONTEXT);
        context.add(KEY_CONTEXT);
        let overlays = self.modes.overlays();
        tab_order(settings_page::frame(window, parts, page, overlays, cx))
            .key_context(context)
            .on_action(|_: &CloseSettings, window, _| window.remove_window())
    }
}

fn chords() -> [&'static str; 2] {
    if cfg!(target_os = "macos") {
        ["cmd-,", "cmd-w"]
    } else {
        ["ctrl-,", "ctrl-w"]
    }
}

pub fn bind_keys(cx: &mut App) {
    let [open, close] = chords();
    cx.bind_keys([
        KeyBinding::new(open, OpenSettings, None),
        KeyBinding::new(close, CloseSettings, Some(KEY_CONTEXT)),
        KeyBinding::new("escape", CloseSettings, Some(KEY_CONTEXT)),
    ]);
}

pub fn gear(shell: Entity<Shell>) -> Stateful<Div> {
    let shown = if cfg!(target_os = "macos") {
        "Settings (Cmd+,)"
    } else {
        "Settings (Ctrl+,)"
    };
    labelled(
        icon_button("title-settings", glyph::GEAR, None, true),
        "Settings",
    )
    .flex_none()
    .occlude()
    .hoverable_tooltip(tip(shown))
    .on_click(move |_, _, cx| open(&shell, cx))
}

pub fn open(shell: &Entity<Shell>, cx: &mut App) {
    let opened = cx.try_global::<OpenWindow>().map(|opened| opened.0);
    let shown = opened.is_some_and(|handle| {
        handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    });
    if !shown {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        let options = chrome::window_options(TITLE, bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT)));
        let shell = shell.clone();
        let Ok(handle) = cx.open_window(options, |window, cx| {
            cx.new(|cx| SettingsWindow::new(shell, window, cx))
        }) else {
            return;
        };
        cx.set_global(OpenWindow(handle));
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    }
    cx.activate(true);
}
