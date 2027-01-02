use harness_remote::seal::PublicKey;

use super::{NOT_SHARED, facts, not_shared};
use crate::desk::Desk;
use crate::link::beside::devices::DevicesAct;

impl Desk {
    pub(in crate::desk) fn act_on_devices(&mut self, act: &DevicesAct) {
        match act {
            DevicesAct::Share { is_on } => self.share(*is_on),
            DevicesAct::OtherPort => self.use_other_port(),
            DevicesAct::Pair => self.invite(),
            DevicesAct::StopPairing => {
                if let Some(host) = &self.remote.host {
                    host.withdraw();
                }
                self.forget_old_code();
            }
            DevicesAct::CopyLink => {
                if let Some(code) = &self.remote.code {
                    self.host.copy_secret(code.invitation.to_link().to_string());
                }
            }
            DevicesAct::Unpair { key } => {
                if let Ok(key) = key.parse() {
                    self.unpair(&key);
                }
            }
            DevicesAct::SeesOurs { key, is_on } => {
                if let Ok(key) = key.parse() {
                    self.let_see(&key, *is_on);
                }
            }
        }
    }

    fn share(&mut self, is_on: bool) {
        let Some(file) = &mut self.remote.file else {
            return;
        };
        if file.now().is_on == is_on {
            return;
        }
        file.change(|sharing| sharing.is_on = is_on);
        self.remote.stop();
        self.start_sharing();
    }

    fn use_other_port(&mut self) {
        if let Some(file) = &mut self.remote.file {
            file.change(|sharing| sharing.port = None);
        }
        self.remote.stop();
        self.start_sharing();
    }

    fn unpair(&mut self, key: &PublicKey) {
        let Some(file) = &mut self.remote.file else {
            return;
        };
        file.change(|sharing| sharing.devices.retain(|device| device.key != *key));
        self.refuse_acts_of(key, NOT_SHARED);
        self.remote.guests.forget(key);
        self.remote.questions.retain(|one| one.key != *key);
        if let Some(host) = &self.remote.host {
            host.unpair(key);
        } else {
            self.start_sharing();
        }
    }

    fn let_see(&mut self, key: &PublicKey, is_on: bool) {
        let Some(file) = &mut self.remote.file else {
            return;
        };
        file.change(|sharing| {
            let mut devices = sharing.devices.iter_mut();
            if let Some(device) = devices.find(|device| device.key == *key) {
                device.sees_ours = is_on;
            }
        });
        if !is_on {
            self.refuse_acts_of(key, NOT_SHARED);
            for (link, thread) in self.remote.guests.close_all_of(key) {
                self.send_to(link, &not_shared(thread));
            }
        }
        let list = if is_on {
            self.whole_list()
        } else {
            facts::empty()
        };
        for (link, guest) in self.remote.guests.watching() {
            if guest == *key {
                self.send_to(link, &list);
            }
        }
    }
}
