use gpui::{AnyElement, ClipboardItem, Context, Window};

use super::sub_agent::source::Source;
use super::{Pane, PaneEvent};
use crate::server::command::{Answer, Command};
use crate::thread::question::Pick;
use crate::thread::state::{Retry, State};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    Told { has_waiting: bool },
    Halted,
    Nothing,
    Failed,
}

impl Pane {
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        let retry = self.thread.retry();
        if retry.is_some() {
            self.release_agents();
            self.send_waiting(cx);
        }
        match retry {
            Some(Retry::Open) if self.connection.is_some() => {
                self.asked = false;
                self.begin(cx);
            }
            Some(Retry::Open | Retry::Connect) => {
                self.asked = false;
                cx.emit(PaneEvent::Retry);
            }
            Some(Retry::GoOn) | None => {}
        }
        cx.notify();
    }

    pub fn stop_by_user(&mut self, cx: &mut Context<Self>) {
        self.set_halted(true, cx);
        self.stop(cx);
    }

    pub(super) fn set_halted(&mut self, halted: bool, cx: &mut Context<Self>) {
        if self.halted != halted {
            self.halted = halted;
            cx.emit(PaneEvent::Halted(halted));
        }
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if self.give_up_held(cx) {
            return;
        }
        if self.thread.stop() {
            self.command(Command::Interrupt {
                thread: self.thread.id,
            });
            cx.notify();
        }
    }

    pub fn stop_by_agent(&mut self, by: &str, cx: &mut Context<Self>) -> Stopped {
        if !self.has_to_deliver() {
            return match self.thread.state() {
                State::Failed(_) => Stopped::Failed,
                _ => Stopped::Nothing,
            };
        }
        self.hold();
        if !self.give_up_held(cx) && self.thread.stop_by_agent(by) {
            self.command(Command::Interrupt {
                thread: self.thread.id,
            });
        }
        self.queue_changed(cx);
        cx.notify();
        if self.halted {
            return Stopped::Halted;
        }
        let is_queued = self.thread.queue().messages().next().is_some();
        let is_steered = self.thread.unsettled().next().is_some();
        Stopped::Told {
            has_waiting: is_queued || is_steered,
        }
    }

    pub fn answer(&mut self, request: u64, choice: &str, cx: &mut Context<Self>) {
        if self.thread.answer(request) {
            self.command(Command::Answer {
                thread: self.thread.id,
                request,
                choice: choice.to_string(),
            });
            cx.notify();
        }
    }

    pub fn pick(&mut self, request: u64, question: usize, pick: Pick, cx: &mut Context<Self>) {
        self.thread.pick(request, question, pick);
        cx.notify();
    }

    pub fn type_other(
        &mut self,
        request: u64,
        question: usize,
        typed: &str,
        cx: &mut Context<Self>,
    ) {
        self.thread.type_other(request, question, typed);
        self.requests.stay();
        cx.notify();
    }

    pub fn reply(&mut self, request: u64, cx: &mut Context<Self>) {
        if let Some(answers) = self.thread.reply(request) {
            self.close_question(request, Some(answers), cx);
        }
    }

    pub fn decline(&mut self, request: u64, cx: &mut Context<Self>) {
        if self.thread.answer_question(request) {
            self.close_question(request, None, cx);
        }
    }

    fn close_question(
        &mut self,
        request: u64,
        answers: Option<Vec<Answer>>,
        cx: &mut Context<Self>,
    ) {
        self.command(Command::Reply {
            thread: self.thread.id,
            request,
            answers,
        });
        self.requests.refocus();
        cx.notify();
    }

    pub fn copy_selected(&mut self, cx: &mut Context<Self>) {
        let selected = self.drawn_conversation().selected_text(cx);
        let in_request = || self.requests.selected_text(cx);
        let is_in_thread = self.sub_agent.is_none();
        match selected.or_else(|| is_in_thread.then(in_request).flatten()) {
            Some(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            None => cx.propagate(),
        }
    }

    pub fn toggle_card(&mut self, at: usize, cx: &mut Context<Self>) {
        self.drawn_conversation().toggle_card(at);
        cx.notify();
    }

    pub fn toggle_run(&mut self, at: usize, cx: &mut Context<Self>) {
        self.drawn_conversation().toggle_run(at);
        cx.notify();
    }

    pub fn reveal_request(&mut self, cx: &mut Context<Self>) {
        self.requests.reveal(&self.thread);
        cx.notify();
    }

    pub(super) fn conversation_row(
        &mut self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some((view, run)) = self.sub_agent.as_mut().zip(self.thread.opened_sub_agent()) {
            let source = Source::of_run(&self.thread, run);
            return view.conversation.row(at, &source, &self.roots, window, cx);
        }
        self.read_pictures(at, cx);
        let source = Source::of_thread(&self.thread);
        self.conversation.row(at, &source, &self.roots, window, cx)
    }
}
