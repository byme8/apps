use super::{Talk, Told};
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

impl Talk {
    pub fn act_by_hand(&mut self, act: Act, speed: Speed) {
        let act = Box::new(act);
        self.by_hand(ByHand::Act { act, speed });
    }

    pub fn play_by_hand(&mut self, scenario: String, speed: Speed, hold: Option<u32>) {
        self.by_hand(ByHand::Play {
            scenario,
            speed,
            hold,
        });
    }

    fn by_hand(&mut self, asked: ByHand) {
        if self.is_waiting() || self.copy.problem().is_some() {
            return;
        }
        if self.thread.preparing().is_some() {
            self.by_hand = Some(asked);
        } else if matches!(self.thread.state(), State::Closed | State::Loading) {
            self.by_hand = Some(asked);
            self.wake();
        } else {
            self.perform(asked);
        }
    }

    pub(super) fn go_on_by_hand(&mut self) {
        match self.thread.state() {
            State::Closed | State::Loading => {}
            State::Failed(_) => self.forget_by_hand(),
            State::Idle if self.thread.is_held() => {}
            State::Idle | State::Working | State::Waiting => {
                if let Some(asked) = self.by_hand.take() {
                    self.perform(asked);
                }
            }
        }
    }

    pub(super) fn forget_by_hand(&mut self) {
        self.by_hand = None;
    }

    fn perform(&mut self, asked: ByHand) {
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
            self.set_halted(false);
            self.thread.taken(outgoing.id);
            self.save();
            self.tell(Told::Prompted(scenario.clone()));
            self.tell(Told::Stirred);
        }
        self.command(Command::Play {
            thread,
            scenario,
            speed,
            hold,
            opens_turn,
        });
    }
}
