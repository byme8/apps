use std::time::Instant;

use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, Global, IntoElement, Render,
    ScrollHandle, SharedString, Subscription, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowHandle, WindowOptions, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::{
    TitleBarState, app_mark, breadcrumb, leading_inset, top_row, window_controls, window_edges,
};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{fonts, palette, space, text};

use crate::command_dialog::{CommandHost, DialogSlot};
use crate::commands::Store;
use crate::launcher::Launcher;

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 640.0;
const MIN_WIDTH: f32 = 560.0;
const MIN_HEIGHT: f32 = 400.0;
pub const TITLE: &str = "Start Settings";
const APP_NAME: &str = "Start";
const PAGE_NAME: &str = "Settings";

pub struct Shared {
    pub launcher: WindowHandle<Launcher>,
    pub store: Entity<Store>,
    pub hotkey: Option<crate::hotkey::Hotkey>,
    pub hotkey_error: Option<SharedString>,
    pub settings: Option<WindowHandle<Settings>>,
    pub env: Option<WindowHandle<crate::env_window::EnvWindow>>,
}

impl Global for Shared {}

pub fn open(cx: &mut App) {
    let Some(shared) = cx.try_global::<Shared>() else {
        return;
    };
    let (launcher, existing) = (shared.launcher, shared.settings);
    let _ = launcher.update(cx, |_, window, _| crate::window_ctl::hide(window));
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        return;
    }
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(TITLE.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_decorations: Some(WindowDecorations::Client),
            app_owns_titlebar_drag: true,
            window_min_size: Some(size(px(MIN_WIDTH), px(MIN_HEIGHT))),
            ..Default::default()
        },
        |window, cx| cx.new(|cx| Settings::new(window, cx)),
    );
    if let Ok(handle) = opened {
        cx.global_mut::<Shared>().settings = Some(handle);
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    }
    cx.activate(true);
}

pub struct Settings {
    title: TitleBarState,
    pub focus: FocusHandle,
    pub store: Entity<Store>,
    pub launcher: Option<Entity<Launcher>>,
    pub form: DialogSlot,
    pub note: Option<SharedString>,
    pub autostart: bool,
    scroll: ScrollHandle,
    started: Instant,
    _observers: Vec<Subscription>,
}

impl Settings {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let shared = cx.global::<Shared>();
        let store = shared.store.clone();
        let launcher = shared.launcher.entity(cx).ok();
        let mut observers = vec![
            cx.observe(&store, |_, _, cx| cx.notify()),
            ui_kit_gpui::frame::follow(window, cx),
        ];
        if let Some(l) = &launcher {
            observers.push(cx.observe(l, |_, _, cx| cx.notify()));
        }
        Self {
            title: TitleBarState::default(),
            focus: cx.focus_handle(),
            note: store.read(cx).load_error().map(|e| e.to_owned().into()),
            store,
            launcher,
            form: DialogSlot::new(cx),
            autostart: crate::autostart::enabled(),
            scroll: ScrollHandle::new(),
            started: Instant::now(),
            _observers: observers,
        }
    }
}

impl CommandHost for Settings {
    fn slot(&mut self) -> &mut DialogSlot {
        &mut self.form
    }

    fn store(&self) -> &Entity<Store> {
        &self.store
    }

    fn clock(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn dialog_saved(&mut self, result: Result<(), String>, _: &mut Window, _: &mut Context<Self>) {
        self.note = result.err().map(|e| format!("Not saved: {e}").into());
    }

    fn dialog_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let top = top_row("settings-top", &self.title)
            .pl(px(leading_inset()))
            .gap(px(space::ITEM_X * 2.0))
            .child(app_mark(crate::icons::MAGNIFYING_GLASS, APP_NAME, cx))
            .child(div().flex_1().min_w_0().child(breadcrumb(&[PAGE_NAME])))
            .child(window_controls(window, p.canvas));
        let dialog = crate::command_dialog_view::render(self, window, cx);
        let page = div()
            .id("settings-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.page(cx));
        focus_home(div().id("settings"), &self.focus)
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(top)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .child(scrollbar("settings-bar", self.scroll.clone())),
            )
            .child(window_edges(window))
            .children(dialog)
    }
}
