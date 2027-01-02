use super::Talk;
use crate::thread::message::Message;

const MOST_UNSENT: usize = 50;
const UNREADABLE: &str =
    "The conversation cannot be read, so nothing was sent. Press Retry there on the Mac.";
const FULL: &str = "Too many messages wait in this thread already, so nothing was sent.";
const TAKES_NONE: &str =
    "This thread has failed, so nothing was sent. Press Retry there on the Mac, then send again.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Sent,
    Steered,
    Queued { is_held: bool },
}

impl Talk {
    pub fn send_for_guest(&mut self, text: String) -> Result<Way, String> {
        if self.unreadable().is_some() {
            return Err(UNREADABLE.to_string());
        }
        if let Some(why) = self.refusal_without_mode() {
            return Err(format!("{why} That is done on the Mac."));
        }
        let waiting = self.thread.queue().messages().count();
        if waiting + self.thread.unsettled().count() >= MOST_UNSENT {
            return Err(FULL.to_string());
        }
        let goes_now = self.takes_message();
        if !goes_now && !self.can_wait() {
            return Err(TAKES_NONE.to_string());
        }
        let message = Message {
            text,
            by_guest: true,
            ..Message::default()
        };
        if self.is_waiting() {
            let is_held = self.edits_prompt();
            self.start_with(message);
            return Ok(Way::Queued { is_held });
        }
        self.forget_go(goes_now, &message.text);
        Ok(self.send_out(message, goes_now))
    }
}
