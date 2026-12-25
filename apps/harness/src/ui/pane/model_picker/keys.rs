use gpui::{Context, KeyDownEvent, Modifiers, Window};

use super::agents::{Agents, Choice};
use super::column::numbered;
use super::offer::{EFFORT, MODEL};
use super::{Pane, PaneEvent, Side};
use crate::server::event::OptionValue;
use crate::thread::opening::Picked;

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

fn digit(event: &KeyDownEvent, cx: &Context<Pane>) -> Option<usize> {
    let pressed = &event.keystroke;
    if pressed.modifiers != Modifiers::secondary_key(cx) {
        return None;
    }
    let digit: usize = pressed.key.parse().ok()?;
    digit.checked_sub(1).filter(|at| *at < NUMBERED)
}

impl Pane {
    pub(super) fn search_changed(&mut self, cx: &mut Context<Self>) {
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        if let Some(picker) = &mut self.options.picker {
            let query = picker.query(cx);
            picker.models.cursor = None;
            let lines = agents.models(&picker.order, &query);
            picker.models.reveal(&lines, !query.is_empty());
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
        if let Some(at) = digit(event, cx) {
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
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        let query = picker.query(cx);
        match picker.side(window, cx) {
            Some(Side::Models) => {
                let lines = agents.models(&picker.order, &query);
                picker.models.step(&lines, !query.is_empty(), by);
            }
            Some(Side::Effort) => picker.effort.step(&agents.efforts(), false, by),
            None => return,
        }
        cx.notify();
    }

    fn pick_numbered(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let Some(picker) = &self.options.picker else {
            return;
        };
        let lines = agents.models(&picker.order, &picker.query(cx));
        if let Some(choice) = numbered(&lines, at) {
            self.pick_value(Side::Models, choice, window, cx);
        }
    }

    pub(super) fn pick_lit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let Some(picker) = &self.options.picker else {
            return;
        };
        let Some(side) = picker.side(window, cx) else {
            return;
        };
        let lit = match side {
            Side::Models => {
                let query = picker.query(cx);
                let lines = agents.models(&picker.order, &query);
                let lit = picker.models.lit(&lines, !query.is_empty());
                lit.filter(|_| picker.is_model_lit(&query, window))
            }
            Side::Effort => picker.effort.lit(&agents.efforts(), false),
        };
        if let Some(choice) = lit {
            self.pick_value(side, choice, window, cx);
        }
    }

    pub(super) fn pick_value(
        &mut self,
        side: Side,
        choice: Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_own = choice.harness == self.thread.harness();
        if !is_own && !self.thread.can_switch() {
            return;
        }
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let has_effort = is_own && agents.own.effort.is_some();
        let home = self
            .options
            .picker
            .as_ref()
            .map(|picker| picker.home(&agents, cx));
        let Some((picker, home)) = self.options.picker.as_mut().zip(home) else {
            return;
        };
        let id = match side {
            Side::Models => {
                picker.models.cursor = Some(choice.clone());
                picker.effort.cursor = None;
                picker.awaits_effort = !has_effort;
                if has_effort {
                    window.focus(&picker.effort.focus, cx);
                } else if !is_own {
                    window.focus(&home, cx);
                }
                MODEL
            }
            Side::Effort => {
                picker.effort.cursor = Some(choice.clone());
                EFFORT
            }
        };
        let Choice { harness, value } = choice;
        let value = value.map(OptionValue::Choice);
        if is_own {
            if let Some(value) = value {
                self.set_option(id, &value, cx);
            }
        } else {
            let picked: Picked = value
                .map(|value| (id.to_string(), value))
                .into_iter()
                .collect();
            cx.emit(PaneEvent::HarnessPicked { harness, picked });
        }
        cx.notify();
    }
}
