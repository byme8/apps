use std::time::Instant;

use gpui::{Context, FocusHandle, ScrollHandle, Subscription, Window};

use super::{CATEGORIES, Finding};

pub struct QuickFixes {
    pub(super) focus: FocusHandle,
    clock: Instant,
    _frame: Subscription,
    pub(super) scroll: ScrollHandle,
    pub(super) rows: Vec<Row>,
    pub(super) cleaning: bool,
}

#[derive(Default)]
pub(super) struct Row {
    pub selected: bool,
    pub finding: Option<Finding>,
    pub activity: Option<&'static str>,
    pub note: Option<String>,
}

impl Row {
    pub(super) fn can_clean(&self) -> bool {
        self.activity.is_none()
            && self
                .finding
                .as_ref()
                .is_some_and(|finding| finding.target.is_some())
    }
}

impl QuickFixes {
    pub(crate) fn new(window: &mut Window, frame: Subscription, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        window.focus(&focus, cx);
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            weak.upgrade().is_none_or(|view| !view.read(cx).cleaning)
        });
        let mut view = Self {
            focus,
            clock: cx.background_executor().now(),
            _frame: frame,
            scroll: ScrollHandle::new(),
            rows: CATEGORIES.iter().map(|_| Row::default()).collect(),
            cleaning: false,
        };
        view.check_all(cx);
        view
    }

    pub(super) fn now(&self, cx: &Context<Self>) -> f64 {
        (cx.background_executor().now() - self.clock).as_secs_f64()
    }

    pub(super) fn any_active(&self) -> bool {
        self.rows.iter().any(|row| row.activity.is_some())
    }

    pub(super) fn check_all(&mut self, cx: &mut Context<Self>) {
        for index in 0..CATEGORIES.len() {
            self.check_quick_fix(index, cx);
        }
    }

    pub(super) fn check_quick_fix(&mut self, index: usize, cx: &mut Context<Self>) {
        let row = &mut self.rows[index];
        if row.activity.is_some() || self.cleaning {
            return;
        }
        if crate::fixture::enabled() {
            row.finding = Some(super::window::fixture_finding(index, &CATEGORIES[index]));
            cx.notify();
            return;
        }
        row.activity = Some("Checking…");
        row.note = None;
        let source = CATEGORIES[index].source;
        let work = cx
            .background_executor()
            .spawn(async move { source.inspect() });
        cx.spawn(async move |this, cx| {
            let finding = work.await;
            let _ = this.update(cx, |this, cx| {
                let row = &mut this.rows[index];
                row.finding = Some(finding);
                row.activity = None;
                row.selected &= row.can_clean();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    #[cfg(target_os = "macos")]
    pub(super) fn open_xcode(&mut self, index: usize, cx: &mut Context<Self>) {
        let row = &mut self.rows[index];
        if row.activity.is_some() || self.cleaning {
            return;
        }
        row.activity = Some("Opening Xcode…");
        row.note = None;
        let work = cx
            .background_executor()
            .spawn(async { super::command::open_xcode() });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                let row = &mut this.rows[index];
                row.activity = None;
                row.note = Some(match result {
                    Ok(_) => {
                        "Open Xcode Settings › Components to manage simulator runtimes.".into()
                    }
                    Err(error) => format!("Could not open Xcode. {error}"),
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
