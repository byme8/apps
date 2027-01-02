pub mod kept;

use harness_remote::seal::PublicKey;
use harness_remote::wire::{Act, ActResult, FromHost, Id, MOST_TEXT};

use super::NOT_SHARED;
use super::reading::NOT_SHOWN;
use crate::desk::Desk;
use crate::desk::talk::{Talk, Way};
use crate::thread::ThreadId;
use kept::{Known, Waits};

const NOT_YET: &str = "This version of Harness cannot do that for another device yet.";
const EMPTY: &str = "The message is empty, so nothing was sent.";
const TOO_LONG: &str = "The message is too long, so nothing was sent. Shorten it.";
const BUSY: &str = "Too many messages of this device wait to be sent. Try again in a moment.";
const FORGOTTEN: &str = "This message was handled before, and Harness does not know any more how. \
     Look in the thread before you send it again.";
const TOO_MANY: &str = "This device has sent too many messages since Harness started. \
     Start Harness again on the Mac.";
const UNKNOWN_AGENT: &str = "This Harness does not know the agent of that thread, so nothing was sent.";

fn refused(why: impl Into<String>) -> ActResult {
    ActResult::Refused { why: why.into() }
}

fn is_reading(talk: &Talk) -> bool {
    !talk.is_read() && talk.unreadable().is_none()
}

impl From<Way> for ActResult {
    fn from(way: Way) -> Self {
        match way {
            Way::Sent => Self::Sent {},
            Way::Steered => Self::Steered {},
            Way::Queued { is_held } => Self::Queued { is_held },
        }
    }
}

impl Desk {
    pub(super) fn guest_acts(&mut self, key: PublicKey, id: Id, act: Act) {
        match self.remote.acts.known(&key, &id) {
            Known::New => match self.accepted(&key, act) {
                Ok((thread, text)) => {
                    self.remote.acts.wait(Waits {
                        key,
                        id,
                        thread,
                        text,
                    });
                    self.run_acts_in(thread);
                }
                Err(why) => self.end_act(key, id, refused(why)),
            },
            Known::Waits => {}
            Known::Ended(result) => self.tell_done(&key, id, result),
            Known::Forgotten => self.tell_done(&key, id, refused(FORGOTTEN)),
            Known::TooMany => self.tell_done(&key, id, refused(TOO_MANY)),
        }
    }

    fn accepted(&self, key: &PublicKey, act: Act) -> Result<(ThreadId, String), &'static str> {
        if !self.remote.sees_ours(key) {
            return Err(NOT_SHARED);
        }
        let Act::Send { thread, text } = act else {
            return Err(NOT_YET);
        };
        if text.len() > MOST_TEXT {
            Err(TOO_LONG)
        } else if text.trim().is_empty() {
            Err(EMPTY)
        } else if !self.may_show(ThreadId(thread)) {
            Err(NOT_SHOWN)
        } else if !self.remote.acts.has_room(key) {
            Err(BUSY)
        } else {
            Ok((ThreadId(thread), text))
        }
    }

    pub(in crate::desk) fn run_acts_in(&mut self, thread: ThreadId) {
        if self.leaving.is_some() || !self.remote.acts.has_waiting_in(thread) {
            return;
        }
        if self.may_show(thread) {
            self.open_talk(thread);
        }
        if self.talks.get(&thread).is_some_and(is_reading) {
            return;
        }
        for waits in self.remote.acts.take_waiting_in(thread) {
            let result = self.send_from_guest(thread, waits.text);
            self.save_unsent(thread);
            let result = result.map_or_else(refused, ActResult::from);
            self.end_act(waits.key, waits.id, result);
        }
        self.drop_closed();
    }

    fn send_from_guest(&mut self, thread: ThreadId, text: String) -> Result<Way, String> {
        let record = self.store.thread(thread);
        let record = record.filter(|_| self.may_show(thread)).ok_or(NOT_SHOWN)?;
        if self.is_unknown(record) {
            return Err(UNKNOWN_AGENT.to_string());
        }
        let folder = record.folder.clone();
        let talk = self.talk_mut(thread).ok_or(NOT_SHOWN)?;
        if !talk.thread.connected() && !folder.is_dir() {
            let folder = folder.display();
            return Err(format!(
                "The folder {folder} is missing on the Mac, so nothing was sent."
            ));
        }
        talk.send_for_guest(text)
    }

    pub(super) fn refuse_acts_of(&mut self, key: &PublicKey, why: &str) {
        for waits in self.remote.acts.take_waiting(|waits| waits.key == *key) {
            self.end_act(waits.key, waits.id, refused(why));
        }
    }

    fn end_act(&mut self, key: PublicKey, id: Id, result: ActResult) {
        self.remote.acts.end(key, id.clone(), result.clone());
        self.tell_done(&key, id, result);
    }

    fn tell_done(&mut self, key: &PublicKey, id: Id, result: ActResult) {
        let done = FromHost::Done { id, result };
        for link in self.remote.guests.links_of(key) {
            self.send_to(link, &done);
        }
    }
}
