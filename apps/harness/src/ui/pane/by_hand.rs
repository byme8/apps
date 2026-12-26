use gpui::Context;

use super::copy::Copy;
use super::{Pane, PaneEvent};
use crate::server::command::Command;
use crate::server::manual::{Act, Speed};
use crate::thread::message::Message;
use crate::thread::state::State;

pub enum ByHand {
    Play {
        scenario: String,
        speed: Speed,
        hold: Option<u32>,
    },
    Act {
        act: Box<Act>,
        speed: Speed,
    },
}

impl Pane {
    pub fn by_hand(&mut self, asked: ByHand, cx: &mut Context<Self>) {
        if matches!(self.copy.state, Copy::Unreadable(_)) {
            return;
        }
        if self.thread.preparing().is_some() {
            self.by_hand = Some(asked);
        } else if matches!(self.thread.state(), State::Closed | State::Loading) {
            self.by_hand = Some(asked);
            self.wake(cx);
        } else {
            self.perform(asked, cx);
        }
    }

    pub(super) fn go_on_by_hand(&mut self, cx: &mut Context<Self>) {
        match self.thread.state() {
            State::Closed | State::Loading => {}
            State::Failed(_) => self.by_hand = None,
            State::Idle if self.thread.is_held() => {}
            State::Idle | State::Working | State::Waiting => {
                if let Some(asked) = self.by_hand.take() {
                    self.perform(asked, cx);
                }
            }
        }
    }

    fn perform(&mut self, asked: ByHand, cx: &mut Context<Self>) {
        let thread = self.thread.id;
        let (scenario, speed, hold) = match asked {
            ByHand::Act { act, speed } => {
                self.command(Command::Act { thread, act, speed });
                return;
            }
            ByHand::Play {
                scenario,
                speed,
                hold,
            } => (scenario, speed, hold),
        };
        let sent = self.thread.send_by_hand(Message::plain(&scenario));
        let opens_turn = sent.is_some();
        if let Some(outgoing) = sent {
            self.set_halted(false, cx);
            self.thread.taken(outgoing.id);
            self.conversation.follow_end();
            self.save(cx);
            cx.emit(PaneEvent::Prompted(scenario.clone()));
        }
        self.command(Command::Play {
            thread,
            scenario,
            speed,
            hold,
            opens_turn,
        });
        cx.notify();
    }
}
