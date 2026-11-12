use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    App, BackgroundExecutor, ClipboardItem, Context, Div, FocusHandle, KeyBinding, PathPromptOptions, SharedString,
    Window, actions, div, prelude::*, px,
};

use crate::kit::inspect::{self, InspectExt};
use crate::state::{AppState, DevView, Nav, POLL_INTERVAL, Screen, WelcomeChoice};
use crate::theme::{self, text};
use crate::{chrome, columns, devtools, dialogs, inspector, screens};

pub use crate::state::Action;

actions!(
    disk_cleanup,
    [
        Up,
        Down,
        Home,
        End,
        PageUp,
        PageDown,
        First,
        Last,
        Right,
        Left,
        Backspace,
        Space,
        Enter,
        Delete,
        DeletePermanent,
        CycleSort,
        Escape,
        ToggleDevtools,
    ]
);

pub const KEY_CONTEXT: &str = "DiskCleanup";

pub fn bind_keys(cx: &mut App) {
    let ctx = Some(KEY_CONTEXT);
    let mac = cfg!(target_os = "macos");
    let first = if mac { "cmd-pageup" } else { "ctrl-pageup" };
    let last = if mac { "cmd-pagedown" } else { "ctrl-pagedown" };
    let sort = if mac { "cmd-s" } else { "ctrl-s" };
    cx.bind_keys([
        KeyBinding::new("up", Up, ctx),
        KeyBinding::new("down", Down, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("pageup", PageUp, ctx),
        KeyBinding::new("pagedown", PageDown, ctx),
        KeyBinding::new(first, First, ctx),
        KeyBinding::new(last, Last, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("space", Space, ctx),
        KeyBinding::new("enter", Enter, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("shift-delete", DeletePermanent, ctx),
        KeyBinding::new(sort, CycleSort, ctx),
        KeyBinding::new("escape", Escape, ctx),
        KeyBinding::new("f12", ToggleDevtools, ctx),
    ]);
}

pub struct DiskView {
    pub state: AppState,
    pub focus: FocusHandle,
    pub columns: columns::ColumnsUi,
    pub screens: screens::ScreensUi,
    pub dialogs: dialogs::DialogsUi,
    pub chrome: chrome::ChromeUi,
    pub inspector: inspector::InspectorUi,
    pub devtools: devtools::DevtoolsUi,
    pub close_popup: Option<fn(&mut DiskView)>,
    executor: BackgroundExecutor,
    clock: Instant,
    polling: bool,
}

impl DiskView {
    pub fn new(state: AppState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut view = Self {
            state,
            focus,
            columns: Default::default(),
            screens: Default::default(),
            dialogs: Default::default(),
            chrome: Default::default(),
            inspector: Default::default(),
            devtools: Default::default(),
            close_popup: None,
            executor: cx.background_executor().clone(),
            clock: cx.background_executor().now(),
            polling: false,
        };
        view.ensure_polling(cx);
        view
    }

    pub fn now(&self) -> f64 {
        (self.executor.now() - self.clock).as_secs_f64()
    }

    pub fn dispatch(&mut self, action: Action, cx: &mut Context<Self>) {
        self.state.apply(action);
        self.changed(cx);
    }

    pub fn scan(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.dispatch(Action::Scan(path), cx);
    }

    pub fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await
                && let Some(path) = paths.into_iter().next()
            {
                this.update(cx, |this, cx| this.scan(path, cx)).ok();
            }
        })
        .detach();
    }

    pub fn accept_welcome(&mut self, cx: &mut Context<Self>) {
        match self.state.welcome_accept() {
            Some(WelcomeChoice::Drive(path)) => self.scan(path, cx),
            Some(WelcomeChoice::PickFolder) => self.pick_folder(cx),
            None => {}
        }
    }

    pub fn changed(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.state.copy_request.take() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        self.ensure_polling(cx);
        cx.notify();
    }

    fn ensure_polling(&mut self, cx: &mut Context<Self>) {
        if self.polling || !self.state.busy() {
            return;
        }
        self.polling = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL_INTERVAL).await;
                let busy = this.update(cx, |this, cx| {
                    let now = this.now();
                    this.state.tick(now);
                    this.state.poll_jobs();
                    if let Some(text) = this.state.copy_request.take() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                    cx.notify();
                    this.polling = this.state.busy();
                    this.polling
                });
                if !matches!(busy, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    fn key(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut AppState)) {
        f(&mut self.state);
        self.changed(cx);
    }

    fn on_right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.state.current_screen() == Screen::Welcome && !self.state.keys_blocked() {
            self.accept_welcome(cx);
        } else {
            self.key(cx, AppState::enter_folder);
        }
    }

    fn on_escape(&mut self, _: &Escape, _: &mut Window, cx: &mut Context<Self>) {
        match self.close_popup.take() {
            Some(close) => {
                close(self);
                cx.notify();
            }
            None => self.key(cx, AppState::escape),
        }
    }

    fn on_enter(&mut self, _: &Enter, _: &mut Window, cx: &mut Context<Self>) {
        if self.state.current_screen() == Screen::Welcome && !self.state.keys_blocked() {
            self.accept_welcome(cx);
        } else {
            self.key(cx, AppState::reveal_focused);
        }
    }
}

pub fn placeholder(title: &str, detail: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(12.0))
        .border_1()
        .border_color(theme::LINE_STRONG)
        .text_size(px(text::SMALL))
        .text_color(theme::TEXT_DIM)
        .child(
            div()
                .text_size(px(text::BODY))
                .font_weight(theme::STRONG)
                .text_color(theme::TEXT_STRONG)
                .child(title.to_owned()),
        )
        .child(detail)
}

impl Render for DiskView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.now();
        if self.state.tick(now) {
            window.request_animation_frame();
        }
        inspect::begin_frame(self.state.dev_view != DevView::Off, cx);
        let font: SharedString = theme::fonts(cx).body.clone();
        let fade = self.state.screen_fade();
        let body = match self.state.current_screen() {
            Screen::Welcome => screens::welcome(self, window, cx),
            Screen::Scanning => screens::scanning(self, window, cx),
            Screen::Results => div()
                .flex()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(columns::render(self, window, cx))
                .child(inspector::render(self, window, cx))
                .into_any_element(),
        };
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Up, _, cx| this.key(cx, |s| s.nav(Nav::Up))))
            .on_action(cx.listener(|this, _: &Down, _, cx| this.key(cx, |s| s.nav(Nav::Down))))
            .on_action(cx.listener(|this, _: &Home, _, cx| this.key(cx, |s| s.nav(Nav::Home))))
            .on_action(cx.listener(|this, _: &End, _, cx| this.key(cx, |s| s.nav(Nav::End))))
            .on_action(cx.listener(|this, _: &First, _, cx| this.key(cx, |s| s.nav(Nav::Home))))
            .on_action(cx.listener(|this, _: &Last, _, cx| this.key(cx, |s| s.nav(Nav::End))))
            .on_action(cx.listener(|this, _: &PageUp, _, cx| {
                this.key(cx, |s| s.nav(Nav::PageUp))
            }))
            .on_action(cx.listener(|this, _: &PageDown, _, cx| {
                this.key(cx, |s| s.nav(Nav::PageDown))
            }))
            .on_action(cx.listener(Self::on_right))
            .on_action(cx.listener(Self::on_enter))
            .on_action(cx.listener(|this, _: &Left, _, cx| this.key(cx, AppState::back)))
            .on_action(cx.listener(|this, _: &Backspace, _, cx| this.key(cx, AppState::up_root)))
            .on_action(cx.listener(|this, _: &Space, _, cx| {
                this.key(cx, AppState::toggle_mark_focused)
            }))
            .on_action(cx.listener(|this, _: &Delete, _, cx| {
                this.key(cx, |s| s.delete_focused(false))
            }))
            .on_action(cx.listener(|this, _: &DeletePermanent, _, cx| {
                this.key(cx, |s| s.delete_focused(true))
            }))
            .on_action(cx.listener(|this, _: &CycleSort, _, cx| {
                this.key(cx, AppState::cycle_sort_focused)
            }))
            .on_action(cx.listener(Self::on_escape))
            .on_action(cx.listener(|this, _: &ToggleDevtools, _, cx| {
                this.key(cx, |s| s.dev_view = s.dev_view.next())
            }))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::CANVAS)
            .font_family(font)
            .text_size(px(text::BODY))
            .text_color(theme::TEXT)
            .child(chrome::title_bar(self, window, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .opacity(fade)
                    .child(body)
                    .inspect_as("body"),
            )
            .child(screens::status_bar(self, window, cx))
            .child(dialogs::render(self, window, cx))
            .child(chrome::window_edges(self, window, cx))
            .child(devtools::overlay(self, window, cx))
            .inspect_as("window")
    }
}
