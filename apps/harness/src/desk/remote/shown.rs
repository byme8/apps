use std::fmt::Write;

use harness_remote::link::Host;
use qrcodegen::{QrCode, QrCodeEcc};

use super::trouble::Trouble;
use crate::desk::Desk;
use crate::link::beside::devices::{Devices, PairedDevice, PairingCode};
use crate::store::sharing::Device;

const NOT_HELD: &str = "Another Harness has this data, so nothing is shared here.";
const STARTING: &str = "Starting. macOS may ask whether Harness may use its key.";
const QUIET: i32 = 4;

pub fn drawn(link: &str) -> Option<PairingCode> {
    let code = QrCode::encode_text(link, QrCodeEcc::Low).ok()?;
    let size = code.size();
    let mut path = String::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            let run = (x..size).take_while(|at| code.get_module(*at, y)).count() as i32;
            if run > 0 {
                let _ = write!(path, "M{} {}h{run}v1h-{run}z", x + QUIET, y + QUIET);
            }
            x += run.max(1);
        }
    }
    Some(PairingCode {
        path,
        size: (size + 2 * QUIET) as u32,
    })
}

impl Desk {
    fn sharing_trouble(&self) -> Option<String> {
        let Some(file) = &self.remote.file else {
            return self.store.is_listed().then(|| NOT_HELD.to_string());
        };
        let unreadable = file.unreadable().map(|why| {
            format!("The list of your devices cannot be read, so nothing is shared: {why}.")
        });
        let unsaved = || {
            let why = file.unsaved()?;
            Some(format!("The last change is not saved yet: {why}."))
        };
        let trouble = self.remote.trouble.as_ref().map(Trouble::to_string);
        let troubles = trouble.into_iter().chain(unsaved());
        let troubles: Vec<String> = troubles.collect();
        unreadable
            .or_else(|| (!troubles.is_empty()).then(|| troubles.join(" ")))
            .or_else(|| self.remote.outdated.clone())
    }

    fn paired_row(&self, device: &Device) -> PairedDevice {
        PairedDevice {
            key: device.key.to_string(),
            name: device.name.as_str().to_string(),
            sees_ours: device.sees_ours,
            is_connected: self.remote.guests.has(&device.key),
            last_seen: device.last_seen,
        }
    }

    pub(in crate::desk) fn devices_shown(&self) -> Devices {
        let file = self.remote.file.as_ref();
        let usable = file.filter(|file| file.unreadable().is_none());
        let host = self.remote.host.as_ref();
        let code = self.remote.code.as_ref();
        let code = code.filter(|_| host.is_some_and(Host::is_inviting));
        let devices = file.map_or(&[][..], |file| &file.now().devices);
        Devices {
            is_on: self.remote.is_on(),
            can_share: usable.is_some(),
            can_pair: host.is_some(),
            waits: self.remote.is_starting.then(|| STARTING.to_string()),
            trouble: self.sharing_trouble(),
            has_port_taken: matches!(self.remote.trouble, Some(Trouble::PortTaken(_))),
            code: code.map(|code| code.drawn.clone()),
            devices: devices.iter().map(|one| self.paired_row(one)).collect(),
        }
    }
}
