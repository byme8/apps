use std::ffi::OsString;
use std::path::{Path, PathBuf};

const FAKE: &str = "--fake";
const CONSOLE: &str = "--console";
const NO_CONSOLE: &str = "--no-console";
const SCENARIOS: &str = "HARNESS_SCENARIOS";
const SCENARIOS_IN_TREE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/server/scenarios");
const USAGE: &str = "usage: aharness [--folder <path>] [--fake [--no-console]]";

pub type ServerArgs = Vec<OsString>;

pub struct Args {
    pub folder: PathBuf,
    pub server: ServerArgs,
    pub has_console: bool,
}

fn fake_server(has_console: bool) -> ServerArgs {
    let scenarios = std::env::var_os(SCENARIOS).unwrap_or_else(|| SCENARIOS_IN_TREE.into());
    let mut server = vec![FAKE.into(), "--scenarios".into(), scenarios];
    if has_console {
        server.push(CONSOLE.into());
    }
    server
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut args = args.into_iter();
        let mut folder = PathBuf::from(".");
        let mut is_fake = false;
        let mut wants_console = true;
        while let Some(arg) = args.next() {
            if arg == FAKE {
                is_fake = true;
            } else if arg == NO_CONSOLE {
                wants_console = false;
            } else if arg == "--folder" {
                folder = args.next().map(PathBuf::from).ok_or(USAGE)?;
            } else {
                return Err(format!("unknown argument {}\n{USAGE}", arg.display()));
            }
        }
        let has_console = is_fake && wants_console;
        Ok(Self {
            folder: existing(&folder)?,
            server: if is_fake {
                fake_server(has_console)
            } else {
                ServerArgs::new()
            },
            has_console,
        })
    }
}

fn existing(folder: &Path) -> Result<PathBuf, String> {
    let absolute = if folder.as_os_str() == "." {
        std::env::current_dir()
    } else {
        std::path::absolute(folder)
    }
    .map_err(|e| format!("cannot resolve {}: {e}", folder.display()))?;
    if absolute.is_dir() {
        Ok(absolute)
    } else {
        Err(format!("{} is not a folder", absolute.display()))
    }
}
