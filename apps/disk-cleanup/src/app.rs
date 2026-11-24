mod keys;
mod render;

use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    BackgroundExecutor, ClipboardItem, Context, FocusHandle, PathPromptOptions, Window,
    WindowHandle,
};

use crate::state::{AppState, POLL_INTERVAL, Screen, WelcomeChoice};
use crate::{chrome, columns, dialogs, inspector, screens};

pub use crate::state::Action;
pub use keys::*;

pub struct DiskView {
    pub state: AppState,
    pub focus: FocusHandle,
    pub columns: columns::ColumnsUi,
    pub quick_fixes_button: FocusHandle,
    quick_fixes_window: Option<WindowHandle<crate::quick_fixes::QuickFixes>>,
    pub screens: screens::ScreensUi,
    pub dialogs: dialogs::DialogsUi,
    pub chrome: chrome::ChromeUi,
    pub inspector: inspector::InspectorUi,
    pub close_popup: Option<fn(&mut DiskView)>,
    executor: BackgroundExecutor,
    clock: Instant,
    polling: bool,
}

impl DiskView {
    pub fn new(state: AppState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        window.focus(&focus, cx);
        let mut view = Self {
            state,
            focus,
            columns: Default::default(),
            quick_fixes_button: cx.focus_handle().tab_stop(true),
            quick_fixes_window: None,
            screens: Default::default(),
            dialogs: Default::default(),
            chrome: Default::default(),
            inspector: Default::default(),
            close_popup: None,
            executor: cx.background_executor().clone(),
            clock: cx.background_executor().now(),
            polling: false,
        };
        view.ensure_polling(cx);
        view
    }

    pub fn open_quick_fixes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use gpui::{
            AppContext, Bounds, PromptLevel, TitlebarOptions, WindowBounds, WindowOptions, px, size,
        };

        if self.state.keys_blocked() {
            return;
        }
        if let Some(handle) = self.quick_fixes_window
            && handle
                .update(cx, |_, window, _| window.activate_window())
                .is_ok()
        {
            return;
        }
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                window.display(cx).map(|display| display.id()),
                size(px(840.0), px(680.0)),
                cx,
            ))),
            window_min_size: Some(size(px(520.0), px(360.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Quick Fixes".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        match cx.open_window(options, |window, cx| {
            let frame = ui_kit_gpui::frame::follow(window, cx);
            cx.new(|cx| crate::quick_fixes::QuickFixes::new(window, frame, cx))
        }) {
            Ok(handle) => self.quick_fixes_window = Some(handle),
            Err(error) => {
                let prompt = window.prompt(
                    PromptLevel::Warning,
                    "Could not open Quick Fixes",
                    Some(&error.to_string()),
                    &["OK"],
                    cx,
                );
                cx.spawn(async move |_, _| {
                    let _ = prompt.await;
                })
                .detach();
            }
        }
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
