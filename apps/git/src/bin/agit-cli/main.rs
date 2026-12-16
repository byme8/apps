#![allow(dead_code, unused_imports)]

#[path = "../../git/binary.rs"]
mod binary;
#[path = "../../cli.rs"]
mod cli;
#[path = "../../git/cmd.rs"]
mod cmd;
#[path = "../../keymap_file.rs"]
mod keymap_file;
#[path = "../../git/piped.rs"]
mod piped;
#[path = "../../recent.rs"]
mod recent;
#[path = "../../recent_json.rs"]
mod recent_json;
#[path = "../../state_file.rs"]
mod state_file;
mod ui;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Stdio;

const GUI_STEM: &str = "agit";

fn launch_flag_values(flag: &str) -> Option<usize> {
    match flag {
        "--compare" => Some(2),
        "--select" | "--mode" | "--message" | "--popup" => Some(1),
        "--settings" => Some(0),
        _ if flag.starts_with("--settings=") => Some(0),
        _ => None,
    }
}

fn only_launch_args(args: &[OsString]) -> bool {
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let text = arg.to_string_lossy();
        if !text.starts_with('-') {
            continue;
        }
        match launch_flag_values(&text) {
            Some(values) => {
                for _ in 0..values {
                    rest.next();
                }
            }
            None => return false,
        }
    }
    true
}

fn gui_exe() -> Result<PathBuf, i32> {
    match std::env::current_exe() {
        Ok(me) => Ok(me.with_file_name(format!("{GUI_STEM}{}", std::env::consts::EXE_SUFFIX))),
        Err(e) => {
            eprintln!("error: cannot find {GUI_STEM}: {e}");
            Err(1)
        }
    }
}

fn start_failed(gui: &std::path::Path, e: std::io::Error) -> i32 {
    eprintln!("error: cannot start {}: {e}", gui.display());
    1
}

fn print_roles(args: &[OsString]) -> i32 {
    let gui = match gui_exe() {
        Ok(gui) => gui,
        Err(code) => return code,
    };
    match cmd::program(&gui).args(args).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => start_failed(&gui, e),
    }
}

fn open_window(args: &[OsString]) -> i32 {
    let gui = match gui_exe() {
        Ok(gui) => gui,
        Err(code) => return code,
    };
    let started = cmd::program(&gui)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match started {
        Ok(_) => 0,
        Err(e) => start_failed(&gui, e),
    }
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let code = cli::run(&args).unwrap_or_else(|| {
        if args.first().is_some_and(|a| a == "--roles") {
            print_roles(&args)
        } else if only_launch_args(&args) {
            open_window(&args)
        } else {
            cli::usage_error()
        }
    });
    std::process::exit(code);
}
