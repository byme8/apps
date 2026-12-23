use gpui::{AnyElement, ClipboardItem, Context, Window};

use super::{Pane, PaneEvent};
use crate::server::command::{Answer, Command};
use crate::thread::question::Pick;
use crate::thread::state::Retry;

impl Pane {
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        match self.thread.retry() {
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
        let selected = self.conversation.selected_text(cx);
        match selected.or_else(|| self.requests.selected_text(cx)) {
            Some(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            None => cx.propagate(),
        }
    }

    pub fn toggle_card(&mut self, at: usize, cx: &mut Context<Self>) {
        self.conversation.toggle_card(at);
        cx.notify();
    }

    pub fn toggle_run(&mut self, at: usize, cx: &mut Context<Self>) {
        self.conversation.toggle_run(at);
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
        self.read_pictures(at, cx);
        self.conversation
            .row(at, &self.thread, &self.roots, window, cx)
    }
}
