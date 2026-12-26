use std::time::Duration;

use gpui::{Context, KeyDownEvent, Modifiers, Window};

use super::focus::in_a_field;
use super::{Parts, Requests, asked};
use crate::thread::Thread;
use crate::thread::question::Pick;
use crate::ui::pane::Pane;

const MOVE_ON: Duration = Duration::from_millis(200);

impl Requests {
    fn toggle(&mut self) {
        self.folded = !self.folded;
        self.moving = None;
        self.takes_focus = !self.folded && self.shows_questions();
    }

    pub fn set_aside(&mut self) {
        if self.shows_questions() {
            self.folded = true;
            self.moving = None;
        }
    }

    pub fn refocus(&mut self) {
        self.takes_focus = true;
    }

    pub fn stay(&mut self) {
        self.moving = None;
    }

    pub fn reveal(&mut self, thread: &Thread) {
        if let Some(first) = asked::first(thread) {
            self.show(first);
        }
    }

    pub fn show(&mut self, request: u64) {
        if self.shown != Some(request) {
            self.shown = Some(request);
            self.turned();
        }
        self.folded = false;
        self.takes_focus = self.shows_questions();
    }

    fn step(&mut self, forward: bool) {
        let at = self.shown_at().and_then(|at| {
            if forward {
                at.checked_add(1)
            } else {
                at.checked_sub(1)
            }
        });
        if let Some(view) = at.and_then(|at| self.views.get(at)) {
            self.shown = Some(view.id);
            self.turned();
        }
    }

    fn turn_to(&mut self, question: usize) {
        if let Some(view) = self.view_mut()
            && let Parts::Questions(questions) = &mut view.parts
        {
            questions.at = question;
            self.turned();
            self.takes_focus = true;
        }
    }

    fn asked(&self) -> Option<(u64, usize)> {
        let view = self.view().filter(|_| !self.folded)?;
        Some((view.id, view.questions()?.at))
    }
}

impl Pane {
    pub fn next_question(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some((request, at)) = self.requests.asked() else {
            return;
        };
        let requested = asked::of(self.thread());
        let step = requested
            .iter()
            .find(|open| open.id() == request)
            .and_then(|open| open.step(at));
        match step {
            Some(step) if step.is_ready && step.is_last => self.reply(request, cx),
            Some(step) if step.is_ready => self.requests.turn_to(at + 1),
            _ => return,
        }
        cx.notify();
    }

    pub fn previous_question(&mut self, cx: &mut Context<Self>) {
        if let Some((_, at)) = self.requests.asked()
            && let Some(before) = at.checked_sub(1)
        {
            self.requests.turn_to(before);
            cx.notify();
        }
    }

    pub(super) fn toggle_request(&mut self, cx: &mut Context<Self>) {
        self.requests.toggle();
        cx.notify();
    }

    pub(super) fn step_request(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.requests.step(forward);
        cx.notify();
    }

    pub(super) fn choose(
        &mut self,
        choice: usize,
        moves_on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((request, at)) = self.requests.asked() else {
            return;
        };
        let requested = asked::of(self.thread());
        let step = requested
            .iter()
            .find(|open| open.id() == request)
            .and_then(|open| open.step(at));
        let Some(step) = step.filter(|step| choice < step.question.choices.len()) else {
            return;
        };
        let moves_on = moves_on && !step.is_last && !step.question.multiple;
        self.pick(request, at, Pick::Choice(choice), cx);
        self.requests.scroll.scroll_to_item(choice + 1);
        self.requests.moving = moves_on.then(|| {
            cx.spawn_in(window, async move |pane, cx| {
                cx.background_executor().timer(MOVE_ON).await;
                let _ = pane.update_in(cx, |pane, window, cx| pane.next_question(window, cx));
            })
        });
    }

    pub fn digit_pressed(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pressed = &event.keystroke;
        let digit = pressed.key.parse::<usize>().ok();
        let Some(choice) = digit.and_then(|digit| digit.checked_sub(1)) else {
            return;
        };
        let answering = self.requests.answering.as_ref();
        let is_answering = answering.is_some_and(|field| field.is_focused(window));
        let picks = if pressed.modifiers == Modifiers::alt() {
            is_answering
        } else {
            !pressed.modifiers.modified() && !in_a_field(window)
        };
        if picks && !event.is_held && self.requests.asked().is_some() {
            cx.stop_propagation();
            self.choose(choice, true, window, cx);
        }
    }
}
