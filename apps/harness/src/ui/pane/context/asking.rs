use gpui::Context;

use crate::server::command::Command;
use crate::thread::opening::held::Sent;
use crate::thread::topics::SmallRequest;
use crate::ui::pane::Pane;

impl Pane {
    pub(in crate::ui::pane) fn go(&mut self, sent: Sent, cx: &mut Context<Self>) {
        match sent {
            Sent::Now(outgoing) => {
                if outgoing.message.from.is_some() {
                    self.unsent_changed(cx);
                }
                self.prompt(outgoing, cx);
            }
            Sent::Ask(request) => self.ask_small(request, cx),
            Sent::Held => {
                self.save(cx);
                self.wake(cx);
            }
        }
    }

    fn ask_small(&mut self, request: SmallRequest, cx: &mut Context<Self>) {
        self.save(cx);
        self.command(Command::AskSmall {
            thread: self.thread.id,
            harness: self.thread.harness().to_string(),
            instructions: request.instructions.to_string(),
            text: request.text,
            form: request.form,
            request: request.number,
        });
        cx.notify();
    }

    pub(in crate::ui::pane) fn stop_small(&self) {
        self.command(Command::StopSmall {
            thread: self.thread.id,
        });
    }
}
