use std::sync::Arc;
use std::time::Duration;

use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};

use super::fake_ops::FakeOps;
use super::fixture::fixture;
use super::{BAR_MARGIN, CMD, WINDOW, isolate_from_shell};
use crate::app::{self, DiskView};
use crate::state::{
    AppState, DELETE_HANDOFF_TIME, DELETE_PROGRESS_TIME, DevView, POLL_INTERVAL, Spawner,
};
use crate::theme;
use ui_kit_gpui::inspect;

pub(super) fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

fn window_bounds() -> Bounds<Pixels> {
    Bounds::new(Default::default(), size(px(WINDOW.0), px(WINDOW.1)))
}

pub(super) struct App<'a> {
    pub(super) cx: &'a mut VisualTestContext,
    pub(super) view: Entity<DiskView>,
}

pub(super) fn launch<'a>(cx: &'a mut TestAppContext, ops: Arc<FakeOps>, spawn: Spawner) -> App<'a> {
    isolate_from_shell();
    cx.update(|cx| {
        theme::install(cx);
        app::bind_keys(cx);
    });
    let window = cx.open_window(size(px(WINDOW.0), px(WINDOW.1)), move |window, cx| {
        let mut state = AppState::with_tree(fixture(), ops);
        state.spawn_delete = spawn;
        state.dev_view = DevView::Off;
        DiskView::new(state, window, cx)
    });
    let view = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    App { cx, view }
}

impl App<'_> {
    pub(super) fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub(super) fn press_command(&mut self, key: &str) {
        self.press(&format!("{CMD}-{key}"));
    }

    pub(super) fn frame(&mut self) {
        self.view.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    pub(super) fn advance(&mut self, by: Duration) {
        self.cx.executor().advance_clock(by);
        self.frame();
    }

    pub(super) fn poll(&mut self) {
        self.advance(POLL_INTERVAL);
    }

    pub(super) fn settle_bar(&mut self) {
        self.advance(Duration::from_secs_f64(DELETE_PROGRESS_TIME) + BAR_MARGIN);
    }

    pub(super) fn settle(&mut self) {
        let handoff = DELETE_PROGRESS_TIME + 3.0 * DELETE_HANDOFF_TIME;
        self.advance(Duration::from_secs_f64(handoff) + POLL_INTERVAL);
    }

    pub(super) fn read<R>(&mut self, f: impl FnOnce(&DiskView) -> R) -> R {
        self.view.update(self.cx, |view, _| f(view))
    }

    pub(super) fn state<R>(&mut self, f: impl FnOnce(&AppState) -> R) -> R {
        self.read(|view| f(&view.state))
    }

    pub(super) fn inspected(&mut self, name: &str) -> Vec<Bounds<Pixels>> {
        self.view.update(self.cx, |view, cx| {
            view.state.dev_view = DevView::Structure;
            cx.notify();
        });
        self.cx.run_until_parked();
        let found = self.cx.update(|_, cx| {
            inspect::entries(cx)
                .iter()
                .filter(|e| e.name == name)
                .map(|e| e.bounds)
                .collect::<Vec<_>>()
        });
        self.view.update(self.cx, |view, cx| {
            view.state.dev_view = DevView::Off;
            cx.notify();
        });
        self.cx.run_until_parked();
        found
    }

    pub(super) fn bounds(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.frame();
        let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    pub(super) fn click(&mut self, at: gpui::Point<Pixels>) {
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub(super) fn click_button(&mut self, selector: &str) {
        let button = self
            .bounds(selector)
            .unwrap_or_else(|| panic!("no rendered {selector:?} button"));
        assert!(
            inside(button, window_bounds()),
            "the {selector:?} button {button:?} is outside the window"
        );
        self.click(button.center());
    }
}
