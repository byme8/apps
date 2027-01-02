use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use harness_remote::link::Ourselves;
use harness_remote::seal::DeviceKey;
use harness_remote::wire::{DeviceKind, DeviceName};

use super::Shown;

pub fn ourselves(folder: &Path, name: &str, device: DeviceKind) -> Shown<Ourselves> {
    fs::create_dir_all(folder)?;
    let path = folder.join("key");
    let key = match fs::read(&path) {
        Ok(private) => DeviceKey::from_private(private.as_slice().try_into()?),
        Err(_) => {
            let key = DeviceKey::generate();
            let mut options = OpenOptions::new();
            let mut file = options
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)?;
            file.write_all(&**key.private_to_store())?;
            key
        }
    };
    Ok(Ourselves {
        key,
        name: DeviceName::from(name.to_string()),
        device,
    })
}

pub fn lines(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}
