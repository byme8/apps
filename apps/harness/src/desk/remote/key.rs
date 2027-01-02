use std::io::ErrorKind;
use std::path::PathBuf;
use std::{fs, io};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use harness_remote::seal::{DeviceKey, PublicKey};

use super::trouble::Trouble;
use crate::state_file;

const FILE: &str = "device-key";
const DAMAGED: &str = "it is damaged";

#[derive(Clone)]
pub enum Place {
    #[cfg(target_os = "macos")]
    Keychain,
    File(PathBuf),
}

pub struct Known {
    pub host_key: Option<PublicKey>,
    pub has_devices: bool,
}

fn key_of(private: &[u8]) -> Result<DeviceKey, String> {
    let private = private.try_into().map_err(|_| DAMAGED.to_string())?;
    Ok(DeviceKey::from_private(private))
}

impl Place {
    #[cfg(target_os = "macos")]
    pub fn of(folder: PathBuf, may_use_keychain: bool) -> Self {
        if may_use_keychain && keychain::is_signed() {
            Self::Keychain
        } else {
            Self::File(folder.join(FILE))
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn of(folder: PathBuf, _: bool) -> Self {
        Self::File(folder.join(FILE))
    }

    fn read(&self) -> Result<Option<DeviceKey>, String> {
        match self {
            #[cfg(target_os = "macos")]
            Self::Keychain => keychain::read()?.as_deref().map(key_of).transpose(),
            Self::File(path) => {
                let text = match fs::read_to_string(path) {
                    Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                    read => read.map_err(|e: io::Error| e.to_string())?,
                };
                let private = URL_SAFE_NO_PAD.decode(text.trim());
                key_of(&private.map_err(|_| DAMAGED.to_string())?).map(Some)
            }
        }
    }

    fn keep(&self, key: &DeviceKey) -> Result<(), String> {
        let private = key.private_to_store();
        match self {
            #[cfg(target_os = "macos")]
            Self::Keychain => keychain::keep(&**private),
            Self::File(path) => {
                let text = URL_SAFE_NO_PAD.encode(**private);
                state_file::write(path, &text).map_err(|e| e.to_string())
            }
        }
    }

    pub fn key(&self, known: &Known) -> Result<DeviceKey, Trouble> {
        let found = self.read().map_err(Trouble::Key)?;
        if known.has_devices {
            let is_known = |key: &DeviceKey| known.host_key == Some(key.public());
            return found.filter(is_known).ok_or(Trouble::KeyLost);
        }
        if let Some(key) = found {
            return Ok(key);
        }
        let key = DeviceKey::generate();
        self.keep(&key).map_err(Trouble::Key)?;
        Ok(key)
    }
}

#[cfg(target_os = "macos")]
mod keychain {
    use security_framework::base::Error;
    use security_framework::os::macos::code_signing::{Flags, SecCode, SecRequirement};
    use security_framework::passwords::{get_generic_password, set_generic_password};

    const SERVICE: &str = "NoBS Harness";
    const ACCOUNT: &str = "device key";
    const BY_APPLE: &str = "anchor apple generic";
    const NOT_FOUND: i32 = -25300;

    pub fn is_signed() -> bool {
        let check = || -> Result<(), Error> {
            let requirement: SecRequirement = BY_APPLE.parse()?;
            SecCode::for_self(Flags::NONE)?.check_validity(Flags::NONE, &requirement)
        };
        check().is_ok()
    }

    pub fn read() -> Result<Option<Vec<u8>>, String> {
        match get_generic_password(SERVICE, ACCOUNT) {
            Ok(private) => Ok(Some(private)),
            Err(e) if e.code() == NOT_FOUND => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn keep(private: &[u8]) -> Result<(), String> {
        set_generic_password(SERVICE, ACCOUNT, private).map_err(|e| e.to_string())
    }
}
