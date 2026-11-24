use std::path::{Path, PathBuf};

const LABEL: &str = "com.nobs.start";

#[cfg(test)]
pub fn command_line(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

#[cfg(test)]
pub fn runs(registered: &str, exe: &Path) -> bool {
    let registered = registered.trim().trim_matches('"');
    registered.eq_ignore_ascii_case(&exe.display().to_string())
}

#[cfg(test)]
pub fn turned_off(task_manager_switch: &[u8]) -> bool {
    task_manager_switch
        .first()
        .is_some_and(|flag| flag % 2 == 1)
}

fn plist_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        Path::new(&home)
            .join("Library")
            .join("LaunchAgents")
            .join(format!("{LABEL}.plist")),
    )
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn enabled() -> bool {
    let (Ok(exe), Some(path)) = (std::env::current_exe(), plist_path()) else {
        return false;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    text.contains(&xml_escape(&exe.to_string_lossy()))
}

pub fn set(on: bool) -> Result<(), String> {
    let path = plist_path().ok_or("HOME is not set")?;
    if !on {
        return match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_xml = xml_escape(&exe.to_string_lossy());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>Label</key>\n\
  <string>{LABEL}</string>\n\
  <key>ProgramArguments</key>\n\
  <array>\n\
    <string>{exe_xml}</string>\n\
  </array>\n\
  <key>RunAtLoad</key>\n\
  <true/>\n\
</dict>\n\
</plist>\n"
    );
    std::fs::write(&path, plist).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "autostart_tests.rs"]
mod tests;
