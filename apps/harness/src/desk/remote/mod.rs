mod acting;
mod acts;
mod asking;
mod facts;
mod guests;
mod key;
mod network;
mod reading;
mod saving;
mod shown;
mod slots;
mod starting;
mod trouble;

use std::path::PathBuf;
use std::time::Instant;

use harness_remote::link::{Host, HostEvent};
use harness_remote::seal::{Invitation, PublicKey};
use harness_remote::wire::{FromClient, FromHost, Id};

use super::Desk;
use super::timers::Purpose;
use crate::args::RemoteArgs;
use crate::link::beside::devices::PairingCode;
use crate::store::now;
use crate::store::sharing::SharingFile;
use crate::thread::ThreadId;
use acts::kept::Acts;
use asking::Question;
use facts::Told;
use guests::Guests;
use slots::Slot;
use starting::Ready;
use trouble::Trouble;

const NOT_SHARED: &str = "This Mac does not share its threads with this device.";
const NOT_ON: &str = "Sharing was switched off on the Mac, so nothing was sent.";

fn not_shared(thread: ThreadId) -> FromHost {
    FromHost::NotOpen {
        thread: thread.0,
        why: NOT_SHARED.to_string(),
    }
}

pub enum Heard {
    Ready {
        attempt: u64,
        ready: Result<Ready, Trouble>,
    },
    Told {
        attempt: u64,
        event: HostEvent,
        slot: Option<Slot>,
    },
}

struct Code {
    invitation: Invitation,
    drawn: PairingCode,
}

pub struct Remote {
    file: Option<SharingFile>,
    run: Id,
    attempt: u64,
    is_starting: bool,
    host: Option<Host>,
    trouble: Option<Trouble>,
    outdated: Option<String>,
    guests: Guests,
    acts: Acts,
    questions: Vec<Question>,
    code: Option<Code>,
    told: Told,
    shown_at: Option<Instant>,
    share_to: Option<PathBuf>,
    may_use_keychain: bool,
}

impl Remote {
    pub fn new(args: RemoteArgs) -> Self {
        Self {
            file: None,
            run: Id::random(),
            attempt: 0,
            is_starting: false,
            host: None,
            trouble: None,
            outdated: None,
            guests: Guests::default(),
            acts: Acts::default(),
            questions: Vec::new(),
            code: None,
            told: Told::default(),
            shown_at: None,
            share_to: args.share_to,
            may_use_keychain: args.may_use_keychain,
        }
    }

    fn is_on(&self) -> bool {
        self.file.as_ref().is_some_and(|file| file.now().is_on)
    }

    fn is_paired(&self, key: &PublicKey) -> bool {
        let file = self.file.as_ref();
        file.is_some_and(|file| file.device(key).is_some())
    }

    fn sees_ours(&self, key: &PublicKey) -> bool {
        let file = self.file.as_ref();
        let device = file.and_then(|file| file.device(key));
        device.is_some_and(|device| device.sees_ours)
    }

    fn stop(&mut self) {
        self.attempt += 1;
        self.acts.refuse_all_waiting(NOT_ON);
        self.host = None;
        self.guests.clear();
        self.questions.clear();
        self.code = None;
        self.trouble = None;
        self.outdated = None;
    }
}

impl Desk {
    pub(in crate::desk) fn remote_heard(&mut self, heard: Heard) {
        match heard {
            Heard::Ready { attempt, ready } => self.sharing_ready(attempt, ready),
            Heard::Told {
                attempt,
                event,
                slot,
            } => {
                let is_present = attempt == self.remote.attempt && self.remote.host.is_some();
                if is_present && self.leaving.is_none() {
                    self.host_told(event);
                }
                drop(slot);
            }
        }
    }

    fn host_told(&mut self, event: HostEvent) {
        match event {
            HostEvent::InvitationUsed => self.forget_old_code(),
            HostEvent::Asks {
                question,
                key,
                name,
                device,
                digits,
            } => self.remote.questions.push(Question {
                number: question,
                key,
                name,
                kind: device,
                digits,
            }),
            HostEvent::AskEnded { question } => {
                self.remote.questions.retain(|one| one.number != question);
            }
            HostEvent::Entered { link, key, .. } => {
                if self.remote.is_paired(&key) {
                    self.remote.guests.enter(link, key);
                    self.was_seen(&key);
                }
            }
            HostEvent::Said { link, message } => self.guest_said(link, message),
            HostEvent::Left { link } => {
                if let Some(key) = self.remote.guests.leave(link) {
                    self.was_seen(&key);
                }
            }
            HostEvent::Outdated { sentence } => self.remote.outdated = Some(sentence),
        }
    }

    fn was_seen(&mut self, key: &PublicKey) {
        if let Some(file) = &mut self.remote.file {
            file.change(|sharing| {
                let mut devices = sharing.devices.iter_mut();
                if let Some(device) = devices.find(|device| device.key == *key) {
                    device.last_seen = now();
                }
            });
        }
    }

    fn send_to(&mut self, link: u64, message: &FromHost) {
        let host = self.remote.host.as_ref();
        if !host.is_some_and(|host| host.send(link, message)) {
            self.remote.guests.leave(link);
        }
    }

    fn guest_said(&mut self, link: u64, message: FromClient) {
        let key = self.remote.guests.key(link);
        let Some(key) = key.filter(|key| self.remote.is_paired(key)) else {
            return;
        };
        let sees_ours = self.remote.sees_ours(&key);
        match message {
            FromClient::WatchList {} => {
                let list = if sees_ours {
                    self.whole_list()
                } else {
                    facts::empty()
                };
                self.remote.guests.watch(link);
                self.send_to(link, &list);
            }
            FromClient::Open { thread } | FromClient::Older { thread, .. } if !sees_ours => {
                self.send_to(link, &not_shared(ThreadId(thread)));
            }
            FromClient::Open { thread } => self.guest_opens(link, ThreadId(thread)),
            FromClient::Older { thread, before } => {
                self.guest_wants_older(link, ThreadId(thread), before);
            }
            FromClient::Leave {} => self.remote.guests.close(link),
            FromClient::Looking { is_looking } => self.guest_looks(link, is_looking),
            FromClient::Act { id, act } => self.guest_acts(key, id, act),
            FromClient::Hello(_) | FromClient::Unknown => {}
        }
    }

    pub(in crate::desk) fn forget_old_code(&mut self) {
        let host = self.remote.host.as_ref();
        if !host.is_some_and(Host::is_inviting) {
            self.remote.code = None;
            self.timers.clear(Purpose::PairingCode);
        }
    }
}
