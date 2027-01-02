use std::collections::HashSet;
use std::net::TcpListener;
use std::path::Path;

use harness_remote::link::{Host, Ourselves};
use harness_remote::seal::{DeviceKey, INVITATION_LIFE, PublicKey};
use harness_remote::wire::{DeviceKind, DeviceName};

use super::key::{Known, Place};
use super::shown::drawn;
use super::slots::Slots;
use super::trouble::Trouble;
use super::{Code, Heard, network};
use crate::desk::timers::Purpose;
use crate::desk::{Desk, Note, aside};
use crate::state_file;
use crate::store::sharing::SharingFile;

pub struct Ready {
    key: DeviceKey,
    name: DeviceName,
    listener: TcpListener,
    port: u16,
}

fn make_ready(place: &Place, known: &Known, port: Option<u16>) -> Result<Ready, Trouble> {
    let key = place.key(known)?;
    let (listener, port) = network::listen(port)?;
    Ok(Ready {
        key,
        name: network::own_name(),
        listener,
        port,
    })
}

impl Desk {
    pub(in crate::desk) fn open_sharing(&mut self) {
        if !self.store.is_held() {
            return;
        }
        let mut file = SharingFile::open(self.store.folder());
        if self.remote.share_to.is_some() {
            file.change(|sharing| sharing.is_on = true);
        }
        self.remote.file = Some(file);
        self.start_sharing();
    }

    pub(super) fn start_sharing(&mut self) {
        let is_off = !self.remote.is_on() || self.leaving.is_some();
        if is_off || self.remote.is_starting || self.remote.host.is_some() {
            return;
        }
        let Some(file) = &self.remote.file else {
            return;
        };
        let port = file.now().port;
        let known = Known {
            host_key: file.now().host_key,
            has_devices: !file.now().devices.is_empty(),
        };
        self.remote.is_starting = true;
        self.remote.trouble = None;
        let attempt = self.remote.attempt;
        let folder = self.store.folder().to_path_buf();
        let (may, inbox) = (self.remote.may_use_keychain, self.inbox.clone());
        aside("harness-sharing", move || {
            let ready = make_ready(&Place::of(folder, may), &known, port);
            let _ = inbox.send(Note::Remote(Heard::Ready { attempt, ready }));
        });
    }

    pub(super) fn sharing_ready(&mut self, attempt: u64, ready: Result<Ready, Trouble>) {
        self.remote.is_starting = false;
        if attempt != self.remote.attempt {
            drop(ready);
            self.start_sharing();
            return;
        }
        if !self.remote.is_on() || self.leaving.is_some() {
            return;
        }
        match ready.and_then(|ready| self.host_with(ready)) {
            Ok(host) => {
                self.remote.host = Some(host);
                self.share_to_file();
            }
            Err(trouble) => self.remote.trouble = Some(trouble),
        }
    }

    fn host_with(&mut self, ready: Ready) -> Result<Host, Trouble> {
        let Ready {
            key,
            name,
            listener,
            port,
        } = ready;
        let mut paired: HashSet<PublicKey> = HashSet::new();
        if let Some(file) = &mut self.remote.file {
            file.change(|sharing| {
                sharing.port = Some(port);
                sharing.host_key = Some(key.public());
            });
            paired.extend(file.now().devices.iter().map(|device| device.key));
        }
        let device = DeviceKind::Mac;
        let ourselves = Ourselves { key, name, device };
        let (run, attempt) = (self.remote.run.clone(), self.remote.attempt);
        let inbox = self.inbox.clone();
        let slots = Slots::default();
        let tell = move |mut event| {
            let slot = slots.wait_for(&mut event);
            let _ = inbox.send(Note::Remote(Heard::Told {
                attempt,
                event,
                slot,
            }));
        };
        Host::start(listener, ourselves, run, paired, tell)
            .map_err(|e| Trouble::Start(e.to_string()))
    }

    pub(super) fn invite(&mut self) {
        let file = self.remote.file.as_ref();
        let port = file.and_then(|file| file.now().port);
        let (Some(host), Some(port)) = (&self.remote.host, port) else {
            return;
        };
        let addresses = network::addresses(port, self.remote.share_to.is_some());
        if addresses.is_empty() {
            self.remote.trouble = Some(Trouble::NoAddress);
            return;
        }
        let invited = host.invite(addresses).ok().and_then(|invitation| {
            let drawn = drawn(&invitation.to_link())?;
            Some(Code { invitation, drawn })
        });
        match invited {
            Some(code) => {
                self.remote.trouble = None;
                self.remote.outdated = None;
                self.remote.code = Some(code);
                self.timers.set(Purpose::PairingCode, INVITATION_LIFE);
            }
            None => self.remote.trouble = Some(Trouble::Link),
        }
    }

    fn share_to_file(&mut self) {
        let Some(path) = self.remote.share_to.clone() else {
            return;
        };
        self.invite();
        if let Some(code) = &self.remote.code {
            let written = state_file::write(Path::new(&path), &code.invitation.to_link());
            if let Err(e) = written {
                eprintln!("the pairing link was not written: {e}");
            }
        }
    }

    pub(in crate::desk) fn end_sharing(&mut self) {
        self.remote.stop();
        self.save_sharing_again();
    }
}
