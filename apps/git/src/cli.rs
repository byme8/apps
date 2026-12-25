use std::ffi::OsString;
use std::path::PathBuf;

use ui_kit_gpui::suite::THEME;
use ui_kit_gpui::syntax::{SyntaxColors, SyntaxRole};
use ui_kit_gpui::syntax_report::contrast_report;
use ui_kit_gpui::syntax_store::{self, hex_text};
use ui_kit_gpui::theme::{self, Palette};

const USAGE: &str = "usage:
  agit [<repository>] [--settings]     open the window, or show the one that has the repository open
  agit --settings=syntax|keys          open Settings on that page
  agit check-colors [<file>]           check the syntax colours file and exit
  agit check-colors --print-default    print the default colours file and exit
  agit check-keys [<file>]             check the key bindings file and exit
  agit check-keys --print-default      print the default key bindings file and exit
  agit --help                          print this text

check-colors checks <file>, or the file the app reads when none is given
(syntax-colors.yaml in the state folder, A_GIT_STATE_DIR when set). It prints
\"ok: <path>\", one line per role changed from the default, and one \"warning:\"
line per role under its contrast minimum, then exits 0. On an error it prints
\"error: <path>: <message>\" and exits 1. Wrong arguments exit 2.

check-keys does the same for keymap.yaml in the state folder: \"ok: <path>\",
one line per action whose keys differ from the default, and one \"warning:\"
line per pair of actions that share keys in overlapping contexts, then exits 0.
An unknown action, a key gpui does not understand or a YAML error prints
\"error: <path>: <message>\" and exits 1.
";

#[cfg(windows)]
pub fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: AttachConsole takes a process id constant and no pointers; failure only means there is no parent console.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
pub fn attach_console() {}

pub fn run(args: &[OsString]) -> Option<i32> {
    let first = args.first().and_then(|a| a.to_str());
    match first {
        Some("--help" | "-h") if args.len() == 1 => {
            attach_console();
            print!("{USAGE}");
            Some(0)
        }
        Some("check-colors") => {
            attach_console();
            Some(check_colors(&args[1..]))
        }
        Some("check-keys") => {
            attach_console();
            Some(check_keys(&args[1..]))
        }
        _ => None,
    }
}

pub fn usage_error() -> i32 {
    eprint!("{USAGE}");
    2
}

enum Target {
    PrintDefault,
    File(PathBuf),
}

fn target(args: &[OsString], name: &str) -> Result<Target, i32> {
    let mut file: Option<PathBuf> = None;
    for arg in args {
        if arg == "--print-default" {
            if args.len() != 1 {
                return Err(usage_error());
            }
            return Ok(Target::PrintDefault);
        }
        if arg.to_str().is_some_and(|a| a.starts_with("--")) || file.is_some() {
            return Err(usage_error());
        }
        file = Some(PathBuf::from(arg));
    }
    match file.or_else(|| crate::recent::state_dir().map(|dir| dir.join(name))) {
        Some(path) => Ok(Target::File(path)),
        None => {
            eprintln!("error: Git has no settings folder, so there is no {name}.");
            Err(1)
        }
    }
}

fn check_keys(args: &[OsString]) -> i32 {
    use crate::ui::{key_check, key_conflicts, key_table};
    let path = match target(args, crate::keymap_file::FILE_NAME) {
        Err(code) => return code,
        Ok(Target::PrintDefault) => {
            print!("{}", crate::keymap_file::default_text(&key_table::known()));
            return 0;
        }
        Ok(Target::File(path)) => path,
    };
    let shown = path.display();
    if !path.exists() {
        println!("error: {shown}: no such file (the app uses the defaults)");
        return 1;
    }
    let file = match crate::keymap_file::load(&path) {
        Ok(file) => file,
        Err(message) => {
            println!("error: {shown}: {message}");
            return 1;
        }
    };
    let issues = key_check::issues(&file);
    for issue in &issues {
        println!("error: {shown}: {}", issue.text());
    }
    if !issues.is_empty() {
        return 1;
    }
    println!("ok: {shown}");
    for entry in key_table::table() {
        if key_check::overridden(entry, &file) {
            let now = key_check::effective(entry, &file).join(", ");
            let was = entry.defaults.join(", ");
            let now = if now.is_empty() { "none".into() } else { now };
            println!("{}: {now} (default {was})", entry.action);
        }
    }
    for c in key_conflicts::clashes(&file) {
        println!(
            "warning: {} and {} both use {}",
            c.first.action, c.second.action, c.keys
        );
    }
    0
}

fn check_colors(args: &[OsString]) -> i32 {
    let path = match target(args, "syntax-colors.yaml") {
        Err(code) => return code,
        Ok(Target::PrintDefault) => {
            print!("{}", syntax_store::default_text());
            return 0;
        }
        Ok(Target::File(path)) => path,
    };
    let shown = path.display();
    match syntax_store::load(&path) {
        Err(message) => {
            println!("error: {shown}: {message}");
            1
        }
        Ok(None) => {
            println!("error: {shown}: no such file (the app uses the defaults)");
            1
        }
        Ok(Some(pair)) => {
            println!("ok: {shown}");
            let base = theme::base_pair();
            report("dark", &pair.dark, &base.dark, &THEME.dark.palette);
            report("light", &pair.light, &base.light, &THEME.light.palette);
            0
        }
    }
}

fn report(mode: &str, colors: &SyntaxColors, base: &SyntaxColors, palette: &Palette) {
    for role in SyntaxRole::ALL.into_iter().skip(1) {
        let now = hex_text(colors.color(role, palette.text));
        let was = hex_text(base.color(role, palette.text));
        if now != was {
            println!("{mode}.{} {now} (default {was})", role.name());
        }
    }
    for r in contrast_report(colors, palette) {
        if !r.passes() {
            let (value, on) = r.lowest();
            let color = hex_text(colors.color(r.role, palette.text));
            println!(
                "warning: {mode}.{} {color} is {value:.2} on {on}, under {}",
                r.role.name(),
                r.min
            );
        }
    }
}
