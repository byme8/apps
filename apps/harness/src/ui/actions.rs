use gpui::{AnyElement, ClipboardItem, Context, Window};
use ui_kit_gpui::text_field::Copy;

use super::shell::Shell;
use crate::server::ServerState;
use crate::server::command::{Answer, Command};
use crate::server::event::OptionValue;
use crate::server::manual::Speed;
use crate::thread::question::Pick;
use crate::thread::state::{Retry, State};
use crate::thread::{ThreadId, cited_message};

impl Shell {
    pub fn command(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }

    pub fn thread_id(&self) -> ThreadId {
        self.thread.id
    }

    pub fn server_state(&self) -> &ServerState {
        &self.server
    }

    pub fn has_failed(&self) -> bool {
        matches!(self.thread.state(), State::Failed(_))
    }

    pub fn takes_message(&self) -> bool {
        self.thread.connected() && *self.thread.state() == State::Idle
    }

    pub fn play(
        &mut self,
        scenario: &str,
        speed: Speed,
        hold: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        let opens_turn = self.thread.send(scenario);
        if opens_turn {
            self.conversation.follow_end();
        }
        self.command(Command::Play {
            thread: self.thread.id,
            scenario: scenario.to_string(),
            speed,
            hold,
            opens_turn,
        });
        cx.notify();
    }

    pub fn new_session(&self) {
        if let Some(harness) = &self.harness {
            self.command(Command::Create {
                thread: self.thread.id,
                harness: harness.id.clone(),
                folder: self.folder.clone(),
            });
        }
    }

    pub fn submit(&mut self, text: &str) -> bool {
        let sent = self.thread.send(text);
        if sent {
            self.conversation.follow_end();
            self.command(Command::Prompt {
                thread: self.thread.id,
                text: text.to_string(),
            });
        }
        sent
    }

    pub fn send(&mut self, cx: &mut Context<Self>) {
        let message = self.thread.draft.message(&self.composer.text(cx));
        if self.submit(&message) {
            self.thread.draft.clear();
            self.composer.clear(cx);
            cx.notify();
        }
    }

    pub fn give_back(&mut self, refused: String, cx: &mut Context<Self>) {
        let parsed = cited_message::parse(&refused);
        let (citations, text) = parsed.unwrap_or_else(|| (Vec::new(), refused));
        self.thread.draft.give_back(citations);
        if !text.is_empty() {
            self.composer.give_back(text, cx);
        }
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if self.thread.stop() {
            self.command(Command::Interrupt {
                thread: self.thread.id,
            });
            cx.notify();
        }
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        let agent = self.agent();
        match self.thread.retry(&agent) {
            Some(Retry::Connect) if self.connection.is_some() => {
                self.command(Command::Refresh {});
            }
            Some(Retry::Connect) => self.connect(cx),
            Some(Retry::NewSession) => self.new_session(),
            Some(Retry::Resume) | None => {}
        }
        cx.notify();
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
        self.conversation.stay();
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

    fn close_question(&self, request: u64, answers: Option<Vec<Answer>>, cx: &mut Context<Self>) {
        self.command(Command::Reply {
            thread: self.thread.id,
            request,
            answers,
        });
        self.conversation.follow_end();
        let message = self.composer.focus_handle(cx);
        cx.defer(move |cx| {
            if let Some(window) = cx.active_window() {
                let _ = window.update(cx, |_, window, cx| window.focus(&message, cx));
            }
        });
        cx.notify();
    }

    pub fn set_option(&mut self, option: &str, value: &OptionValue, cx: &mut Context<Self>) {
        if self.thread.set_option(option, value) {
            self.command(Command::SetOption {
                thread: self.thread.id,
                option: option.to_string(),
                value: value.clone(),
            });
            cx.notify();
        }
    }

    pub fn open_options(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(option) = self.thread.options().list().get(at) {
            self.options.open(at, option, window, cx);
            cx.notify();
        }
    }

    pub fn copy_selected(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        match self.conversation.selected_text(cx) {
            Some(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            None => cx.propagate(),
        }
    }

    pub fn toggle_card(&mut self, at: usize, cx: &mut Context<Self>) {
        self.conversation.toggle_card(at);
        cx.notify();
    }

    pub fn reveal_request(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.thread.first_request() {
            self.conversation.reveal_request(at);
            cx.notify();
        }
    }

    pub fn conversation_row(
        &self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.conversation
            .row(at, &self.thread, &self.roots, window, cx)
    }
}
