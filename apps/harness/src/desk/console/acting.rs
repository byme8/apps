use super::filled;
use super::saving::Saving;
use super::whys::{Gate, Why};
use crate::desk::Desk;
use crate::link::beside::console::{ConsoleAct, Filled};
use crate::server::command::Command;
use crate::server::manual::{Act, Finish, Speed};
use crate::thread::ThreadId;

fn outcome(has_failed: bool) -> Finish {
    if has_failed {
        Finish::Failed
    } else {
        Finish::Completed
    }
}

impl Desk {
    pub(in crate::desk) fn intend_console(&mut self, act: ConsoleAct) {
        match act {
            ConsoleAct::Play {
                thread,
                scenario,
                speed,
                hold,
            } => {
                let thread = ThreadId(thread);
                if self.why_by_hand(thread, Gate::Play).is_none() {
                    self.note_play(thread, &scenario);
                    self.with_thread(thread, |talk| talk.play_by_hand(scenario, speed, hold));
                }
            }
            ConsoleAct::Use {
                thread,
                form,
                filled,
                speed,
            } => {
                let used = self.use_form(ThreadId(thread), &filled, speed);
                self.console.answer(form, used.err().as_deref());
            }
            ConsoleAct::Control { thread, control } => {
                let thread = ThreadId(thread);
                self.command_by_hand(Command::Playback { thread, control });
            }
            ConsoleAct::Save {
                thread,
                form,
                name,
                about,
            } => {
                let saving = Saving {
                    thread: ThreadId(thread),
                    form,
                    name: name.trim().to_string(),
                };
                self.save_by_hand(saving, about.trim());
            }
            act => self.intend_act(act),
        }
    }

    fn intend_act(&mut self, act: ConsoleAct) {
        let (thread, gate, act, speed): (u64, Gate, Act, Speed) = match act {
            ConsoleAct::Say {
                thread,
                text,
                speed,
            } if !text.trim().is_empty() => (thread, Gate::Act, Act::Say { text }, speed),
            ConsoleAct::Finish {
                thread,
                tool: id,
                has_failed,
                output,
                speed,
            } => {
                let outcome = outcome(has_failed);
                let done = Act::ToolDone {
                    id,
                    outcome,
                    output,
                };
                (thread, Gate::Act, done, speed)
            }
            ConsoleAct::TakeBack {
                thread,
                request: id,
                speed,
            } => (thread, Gate::TakeBack, Act::Withdraw { id }, speed),
            ConsoleAct::End { thread, how, speed } => {
                let gate = if filled::ends_turn_only(how) {
                    Gate::End
                } else {
                    Gate::Act
                };
                (thread, gate, filled::end(how), speed)
            }
            _ => return,
        };
        let thread = ThreadId(thread);
        if self.why_by_hand(thread, gate).is_none() {
            self.act_by_hand(thread, act, speed);
        }
    }

    fn why_by_hand(&mut self, thread: ThreadId, gate: Gate) -> Why {
        self.follow_played(Some(thread));
        self.stand(Some(thread)).why(gate)
    }

    fn use_form(&mut self, thread: ThreadId, filled: &Filled, speed: Speed) -> Result<(), String> {
        if let Some(why) = self.why_by_hand(thread, Gate::Act) {
            return Err(format!("{why}."));
        }
        let act = filled::act(filled)?;
        self.act_by_hand(thread, act, speed);
        Ok(())
    }

    fn act_by_hand(&mut self, thread: ThreadId, act: Act, speed: Speed) {
        let played = self.console.played_mut(thread);
        played.refused = None;
        played.answer = None;
        self.with_thread(thread, |talk| talk.act_by_hand(act, speed));
    }

    fn note_play(&mut self, thread: ThreadId, scenario: &str) {
        let played = self.console.played_mut(thread);
        played.refused = None;
        played.log.note(format!("You played {scenario}."));
    }
}
