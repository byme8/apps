use gpui::{
    App, Context, Div, FocusHandle, Hsla, KeyBinding, MouseButton, MouseDownEvent, Stateful,
    Window, actions, div, prelude::*, px,
};
use ui_kit_gpui::split::SplitSize;
use ui_kit_gpui::text_field::Cancel;
use ui_kit_gpui::theme::{self, palette};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};
use ui_kit_gpui::{elevation, glyph};

use super::Shell;
use super::view::{SIDEBAR_FROM, SIDEBAR_WIDTH, column, filling};

const KEY_CONTEXT: &str = "HarnessThreadsOver";
const LEFT_BESIDE: f32 = 48.0;
const TIP: &str = if cfg!(target_os = "macos") {
    "Threads (Cmd+B)"
} else {
    "Threads (Ctrl+B)"
};

actions!(harness_threads_over, [ShowThreads, HideThreads]);

pub fn bind_keys(cx: &mut App) {
    let show = if cfg!(target_os = "macos") {
        "cmd-b"
    } else {
        "ctrl-b"
    };
    cx.bind_keys([
        KeyBinding::new(show, ShowThreads, None),
        KeyBinding::new("escape", HideThreads, Some(KEY_CONTEXT)),
    ]);
}

pub(super) struct ThreadsOver {
    pub(super) is_open: bool,
    drops_double: bool,
    area: FocusHandle,
}

impl ThreadsOver {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            is_open: false,
            drops_double: false,
            area: cx.focus_handle(),
        }
    }
}

pub(super) fn is_narrow(window: &Window) -> bool {
    window.viewport_size().width < px(SIDEBAR_FROM)
}

impl Shell {
    fn enter_threads(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.sidebar
            .update(cx, |sidebar, cx| sidebar.enter(window, cx));
    }

    fn open_threads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.details_over = false;
        self.threads_over.is_open = true;
        self.enter_threads(window, cx);
        cx.notify();
    }

    pub(super) fn close_threads(&mut self, window: &Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.threads_over.is_open) {
            self.focus_message_soon(window, cx);
            cx.notify();
        }
    }

    pub(super) fn close_threads_by_click(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.threads_over.drops_double |= self.threads_over.is_open;
        self.close_threads(window, cx);
    }

    pub(super) fn outgrow_threads(&mut self, window: &Window, cx: &mut Context<Self>) {
        let is_asking = self.dialog.is_some() || self.sidebar.read(cx).name_dialog().is_some();
        if is_asking {
            self.threads_over.is_open = false;
        } else {
            self.close_threads(window, cx);
        }
    }

    pub(super) fn focus_in_threads(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.threads_over.is_open {
            self.enter_threads(window, cx);
        } else {
            self.focus_message(window, cx);
        }
    }

    fn show_threads(&mut self, _: &ShowThreads, window: &mut Window, cx: &mut Context<Self>) {
        if self.threads_over.is_open {
            self.close_threads(window, cx);
        } else if is_narrow(window) {
            self.open_threads(window, cx);
        } else if self.sidebar.read(cx).has_focus(window, cx) {
            self.focus_message(window, cx);
        } else {
            self.enter_threads(window, cx);
        }
    }

    pub(super) fn with_threads_keys(
        &self,
        root: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        root.on_action(cx.listener(Self::show_threads))
            .when(self.threads_over.is_open, |root| {
                root.capture_action(cx.listener(|shell, _: &Cancel, window, cx| {
                    if !shell.threads_over.area.contains_focused(window, cx) {
                        shell.close_threads(window, cx);
                        cx.stop_propagation();
                    }
                }))
            })
            .when(self.threads_over.drops_double, |root| {
                root.capture_any_mouse_down(cx.listener(|shell, press: &MouseDownEvent, _, cx| {
                    if std::mem::take(&mut shell.threads_over.drops_double)
                        && press.click_count == 2
                    {
                        cx.stop_propagation();
                    }
                }))
            })
    }

    pub(super) fn threads_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        labelled(
            icon_button("threads-toggle", glyph::LIST, None, true),
            "Threads",
        )
        .flex_none()
        .occlude()
        .when(!self.threads_over.is_open, |button| {
            button.tooltip(tip(TIP))
        })
        .on_click(cx.listener(|shell, _, window, cx| shell.open_threads(window, cx)))
    }

    pub(super) fn threads_over(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        if !self.threads_over.is_open {
            return None;
        }
        let p = palette();
        let kept = match self.split.size() {
            SplitSize::Fixed(width) => width,
            _ => SIDEBAR_WIDTH,
        };
        let widest = f32::from(window.viewport_size().width) - LEFT_BESIDE;
        let away = cx.listener(|shell, _: &MouseDownEvent, window, cx| {
            shell.close_threads_by_click(window, cx);
        });
        let shade = div()
            .id("threads-behind")
            .absolute()
            .inset_0()
            .occlude()
            .bg(Hsla::from(p.canvas).opacity(theme::fills().dialog_backdrop))
            .on_mouse_down(MouseButton::Left, away);
        let side = column()
            .id("threads-over")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.threads_over.area)
            .on_action(cx.listener(|shell, _: &HideThreads, window, cx| {
                shell.close_threads(window, cx);
            }))
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .w(px(kept.min(widest)))
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.line)
            .shadow(elevation::menu())
            .child(self.sidebar_head())
            .child(filling(self.sidebar.clone()))
            .child(self.sidebar_foot(cx));
        Some(div().absolute().inset_0().child(shade).child(side))
    }
}
