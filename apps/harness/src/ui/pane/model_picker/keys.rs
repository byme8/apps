use gpui::{Context, KeyDownEvent, Modifiers, Window};

use super::offer::{EFFORT, MODEL, Offer, lines, values};
use super::{Pane, Side};
use crate::server::event::OptionValue;

pub const NUMBERED: usize = 9;

pub struct Shortcut {
    pub drawn: String,
    pub spoken: String,
}

pub fn shortcut(at: usize) -> Option<Shortcut> {
    let (drawn, spoken) = if cfg!(target_os = "macos") {
        ("\u{2318}", "Cmd+")
    } else {
        ("Ctrl+", "Ctrl+")
    };
    (at < NUMBERED).then(|| Shortcut {
        drawn: format!("{drawn}{}", at + 1),
        spoken: format!("{spoken}{}", at + 1),
    })
}

fn numbered(event: &KeyDownEvent, cx: &Context<Pane>) -> Option<usize> {
    let pressed = &event.keystroke;
    if pressed.modifiers != Modifiers::secondary_key(cx) {
        return None;
    }
    let digit: usize = pressed.key.parse().ok()?;
    digit.checked_sub(1).filter(|at| *at < NUMBERED)
}

impl Pane {
    pub(super) fn search_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.options.picker {
            let query = picker.query(cx);
            picker.models.cursor = None;
            if let Some(models) = Offer::of(self.thread.options().list()).models {
                picker.models.reveal(models, &query);
            }
            cx.notify();
        }
    }

    pub(super) fn option_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        if picker.foot.is_open() {
            return;
        }
        picker.awaits_effort = false;
        if let Some(at) = numbered(event, cx) {
            cx.stop_propagation();
            self.pick_numbered(at, window, cx);
            return;
        }
        let by = match event.keystroke.key.as_str() {
            "up" => -1,
            "down" => 1,
            _ => return,
        };
        if event.keystroke.modifiers == Modifiers::default() {
            cx.stop_propagation();
            self.step_option(by, window, cx);
        }
    }

    fn step_option(&mut self, by: isize, window: &Window, cx: &mut Context<Self>) {
        let offer = Offer::of(self.thread.options().list());
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        let query = picker.query(cx);
        match picker.side(window, cx) {
            Some(Side::Models) => picker.models.step(offer.models, &query, by),
            Some(Side::Effort) => picker.effort.step(offer.effort, "", by),
            None => return,
        }
        cx.notify();
    }

    fn pick_numbered(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let offer = Offer::of(self.thread.options().list());
        let query = self.options.picker.as_ref().map(|picker| picker.query(cx));
        let shown = offer.models.zip(query);
        let shown = shown.map(|(models, query)| values(&lines(models, &query)));
        let picked = shown.and_then(|shown| shown.get(at).map(|named| named.value.clone()));
        if let Some(value) = picked {
            self.pick_value(Side::Models, value, window, cx);
        }
    }

    pub(super) fn pick_lit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let offer = Offer::of(self.thread.options().list());
        let Some(picker) = &self.options.picker else {
            return;
        };
        let Some(side) = picker.side(window, cx) else {
            return;
        };
        let lit = match side {
            Side::Models => {
                let query = picker.query(cx);
                let is_shown = picker.is_model_lit(&query, window);
                let models = offer.models.filter(|_| is_shown);
                models.and_then(|models| picker.models.lit(models, &query))
            }
            Side::Effort => offer
                .effort
                .and_then(|effort| picker.effort.lit(effort, "")),
        };
        if let Some(value) = lit {
            self.pick_value(side, value, window, cx);
        }
    }

    pub(super) fn pick_value(
        &mut self,
        side: Side,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let has_effort = Offer::of(self.thread.options().list()).effort.is_some();
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        let id = match side {
            Side::Models => {
                picker.models.cursor = Some(value.clone());
                picker.effort.cursor = None;
                picker.awaits_effort = !has_effort;
                if has_effort {
                    window.focus(&picker.effort.focus, cx);
                }
                MODEL
            }
            Side::Effort => {
                picker.effort.cursor = Some(value.clone());
                EFFORT
            }
        };
        self.set_option(id, &OptionValue::Choice(value), cx);
        cx.notify();
    }
}
