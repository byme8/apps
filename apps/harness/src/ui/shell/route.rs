use gpui::Context;

use super::Shell;
use crate::server::event::Event;
use crate::server::manual::ManualEvent;
use crate::thread::message::Message;

impl Shell {
    pub(super) fn apply(&mut self, batch: Vec<Event>, cx: &mut Context<Self>) {
        for event in batch {
            self.route(event, cx);
        }
        self.send_dev_prompt(cx);
        self.leave_when_stopped(cx);
        cx.notify();
    }

    pub(super) fn send_dev_prompt(&mut self, cx: &mut Context<Self>) {
        if self.takes_message(cx)
            && let Some(prompt) = self.dev_prompt.take()
            && let Some(pane) = self.active_pane().cloned()
        {
            pane.update(cx, |pane, cx| pane.submit(Message::plain(&prompt), cx));
        }
    }

    fn route(&mut self, event: Event, cx: &mut Context<Self>) {
        let thread = match &event {
            Event::Harnesses(_) | Event::Manual(_) | Event::Closed { .. } => None,
            Event::Opening { thread }
            | Event::Opened { thread, .. }
            | Event::Taken { thread, .. }
            | Event::SteerRefused { thread, .. }
            | Event::Update { thread, .. }
            | Event::OptionAnswered { thread, .. }
            | Event::RequestAnswered { thread, .. }
            | Event::SmallAnswered { thread, .. }
            | Event::Ended { thread } => Some(*thread),
        };
        let has_ended = matches!(event, Event::Ended { .. });
        match event {
            Event::Harnesses(harnesses) => {
                self.offered(harnesses, cx);
                cx.emit(ManualEvent::Ready);
            }
            Event::Manual(said) => cx.emit(said),
            Event::Closed { reason } => self.lost(reason, cx),
            event => {
                let Some(thread) = thread else {
                    return;
                };
                let Some(pane) = self.panes.get(&thread).cloned() else {
                    return;
                };
                if matches!(event, Event::Opened { .. }) {
                    cx.emit(ManualEvent::Started(thread));
                }
                pane.update(cx, |pane, cx| pane.apply(event, cx));
                self.tend(thread, true, cx);
                if has_ended {
                    self.drop_closed(cx);
                }
            }
        }
    }
}
