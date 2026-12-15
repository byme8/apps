#![allow(dead_code)]

#[path = "../../examples/showcase/app_theme.rs"]
#[allow(unused)]
pub mod app_theme;

use std::sync::Once;

use gpui::{
    AnyElement, App, Bounds, Context, Entity, IntoElement, Modifiers, Pixels, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};

#[cfg(not(debug_assertions))]
compile_error!("kit UI tests need a debug build: gpui's debug_selector is a no-op in release");

type RenderFn = Box<dyn FnMut(&mut Window, &mut Context<Host>) -> AnyElement>;

pub struct Host {
    render: RenderFn,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(ui_kit_gpui::theme::palette().canvas)
            .child((self.render)(window, cx))
    }
}

fn isolate_from_shell() {
    static ONCE: Once = Once::new();
    // SAFETY: every test calls this before it touches gpui, and `call_once` blocks the other
    // callers until the removal is done, so no code reads the environment concurrently.
    ONCE.call_once(|| unsafe {
        std::env::remove_var(ui_kit_gpui::inspect::REPORT_VARIABLE);
    });
}

pub struct Ui<'a> {
    pub cx: &'a mut VisualTestContext,
    pub host: Entity<Host>,
}

pub fn launch<'a>(
    cx: &'a mut TestAppContext,
    width: f32,
    height: f32,
    render: impl FnMut(&mut Window, &mut Context<Host>) -> AnyElement + 'static,
) -> Ui<'a> {
    isolate_from_shell();
    cx.update(|cx: &mut App| {
        ui_kit_gpui::theme::install(cx, app_theme::theme());
        ui_kit_gpui::bind_keys(cx);
    });
    let window = cx.open_window(size(px(width), px(height)), move |_, _| Host {
        render: Box::new(render),
    });
    let host = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    Ui { cx, host }
}

impl Ui<'_> {
    pub fn frame(&mut self) {
        self.host.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub fn bounds(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.frame();
        let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    pub fn must(&mut self, selector: &str) -> Bounds<Pixels> {
        self.bounds(selector)
            .unwrap_or_else(|| panic!("no element with selector {selector:?}"))
    }

    pub fn click(&mut self, selector: &str) {
        let at = self.must(selector).center();
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub fn window_bounds(&mut self) -> Bounds<Pixels> {
        let size = self.cx.update(|window, _| window.viewport_size());
        Bounds::new(gpui::point(px(0.0), px(0.0)), size)
    }
}

pub fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.top() >= outer.top()
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}
