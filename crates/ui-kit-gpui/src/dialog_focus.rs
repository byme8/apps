use gpui::{App, FocusHandle, Window, actions, prelude::*};

use crate::focus::{FocusNext, FocusPrev, STEP_LIMIT, focus_home, step};

actions!(ui_kit_dialog, [DialogAccept, DialogCancel]);

pub const DIALOG_CONTEXT: &str = "KitDialog";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("enter", DialogAccept, Some(DIALOG_CONTEXT)),
        gpui::KeyBinding::new("escape", DialogCancel, Some(DIALOG_CONTEXT)),
    ]);
}

pub struct DialogFocus {
    scope: FocusHandle,
    initial: FocusHandle,
    opener: Option<FocusHandle>,
    open: bool,
}

impl DialogFocus {
    pub fn new(cx: &mut App) -> Self {
        Self {
            scope: cx.focus_handle(),
            initial: cx.focus_handle().tab_stop(true),
            opener: None,
            open: false,
        }
    }

    pub fn initial(&self) -> &FocusHandle {
        &self.initial
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self, target: Option<&FocusHandle>, window: &mut Window, cx: &mut App) {
        if self.open {
            return;
        }
        self.open = true;
        self.opener = window.focused(cx);
        window.focus(target.unwrap_or(&self.initial), cx);
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut App) -> bool {
        self.open = false;
        match self.opener.take() {
            Some(opener) if opener.is_rendered(window) => {
                window.focus(&opener, cx);
                true
            }
            _ => false,
        }
    }

    pub fn scope<E: InteractiveElement>(
        &self,
        el: E,
        on_cancel: impl Fn(&DialogCancel, &mut Window, &mut App) + 'static,
    ) -> E {
        self.trap(el)
            .on_action(|_: &DialogAccept, _, _| {})
            .on_action(on_cancel)
    }

    pub fn scope_with_default<E: InteractiveElement>(
        &self,
        el: E,
        on_accept: impl Fn(&DialogAccept, &mut Window, &mut App) + 'static,
        on_cancel: impl Fn(&DialogCancel, &mut Window, &mut App) + 'static,
    ) -> E {
        self.trap(el).on_action(on_accept).on_action(on_cancel)
    }

    fn trap<E: InteractiveElement>(&self, el: E) -> E {
        let next = self.scope.clone();
        let prev = self.scope.clone();
        focus_home(el, &self.scope)
            .key_context(DIALOG_CONTEXT)
            .track_focus(&self.scope)
            .capture_action(move |_: &FocusNext, window, cx| cycle(&next, true, window, cx))
            .capture_action(move |_: &FocusPrev, window, cx| cycle(&prev, false, window, cx))
    }
}

fn cycle(scope: &FocusHandle, forward: bool, window: &mut Window, cx: &mut App) {
    cx.stop_propagation();
    let start = window.focused(cx);
    for _ in 0..STEP_LIMIT {
        step(forward, window, cx);
        let now = window.focused(cx);
        if now
            .as_ref()
            .is_some_and(|h| h != scope && scope.contains(h, window))
            || now == start
        {
            return;
        }
    }
    if let Some(start) = start {
        window.focus(&start, cx);
    }
}
