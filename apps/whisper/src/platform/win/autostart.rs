use windows::Win32::System::Registry::HKEY_CURRENT_USER;

use super::registry::{delete_value, write_string};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "Whisper";

pub fn sync(on: bool) -> Result<(), String> {
    if !on {
        return delete_value(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME);
    }
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let command = format!("\"{}\"", exe.display());
    write_string(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME, &command)
}
