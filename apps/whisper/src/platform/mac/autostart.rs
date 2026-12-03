use std::path::{Path, PathBuf};
use std::{fs, io};

const LABEL: &str = "os.nobs.nobs-whisper";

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

fn plist(exe: &Path) -> String {
    let exe_xml = xml_escape(&exe.to_string_lossy());
    format!(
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
    )
}

fn is_installed_copy(exe: &Path) -> bool {
    let user_applications =
        std::env::var_os("HOME").map(|home| Path::new(&home).join("Applications"));
    exe.starts_with("/Applications") || user_applications.is_some_and(|dir| exe.starts_with(dir))
}

pub fn sync(on: bool) -> Result<(), String> {
    let path = plist_path().ok_or("HOME is not set")?;
    if !on {
        return match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if !is_installed_copy(&exe) {
        return Ok(());
    }
    let wanted = plist(&exe);
    if fs::read_to_string(&path).is_ok_and(|current| current == wanted) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&path, wanted).map_err(|e| e.to_string())
}
