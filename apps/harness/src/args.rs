use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ui_kit_gpui::app_dirs;

use crate::instance::{Hold, Wants};

const FAKE: &str = "--fake";
const CONSOLE: &str = "--console";
const NO_CONSOLE: &str = "--no-console";
const DATA: &str = "HARNESS_DATA_DIR";
const DATA_FOLDER: &str = "harness";
const FAKE_FOLDER: &str = "fake";
const SESSIONS_FOLDER: &str = "sessions";
const SCENARIOS: &str = "HARNESS_SCENARIOS";
const SCENARIOS_IN_TREE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/server/scenarios");
const USAGE: &str = "usage: aharness [--folder <path>] [--fake [--no-console]]";

pub type ServerArgs = Vec<OsString>;

pub struct Args {
    pub folder: Option<PathBuf>,
    pub data: PathBuf,
    pub server: ServerArgs,
    pub has_console: bool,
    pub hold: Option<Hold>,
}

fn fake_server(data: &Path, has_console: bool) -> ServerArgs {
    let scenarios = std::env::var_os(SCENARIOS).unwrap_or_else(|| SCENARIOS_IN_TREE.into());
    let mut server = vec![
        FAKE.into(),
        "--scenarios".into(),
        scenarios,
        "--sessions".into(),
        data.join(SESSIONS_FOLDER).into_os_string(),
    ];
    if has_console {
        server.push(CONSOLE.into());
    }
    server
}

fn data_folder(is_fake: bool) -> Result<PathBuf, String> {
    if let Some(chosen) = std::env::var_os(DATA).filter(|chosen| !chosen.is_empty()) {
        let chosen = PathBuf::from(chosen);
        return std::path::absolute(&chosen)
            .map_err(|e| format!("cannot resolve {}: {e}", chosen.display()));
    }
    let own = app_dirs::app(DATA_FOLDER).unwrap_or_else(|| std::env::temp_dir().join(DATA_FOLDER));
    Ok(if is_fake { own.join(FAKE_FOLDER) } else { own })
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut args = args.into_iter();
        let mut folder = None;
        let mut is_fake = false;
        let mut wants_console = true;
        while let Some(arg) = args.next() {
            if arg == FAKE {
                is_fake = true;
            } else if arg == NO_CONSOLE {
                wants_console = false;
            } else if arg == "--folder" {
                let given = args.next().map(PathBuf::from).ok_or(USAGE)?;
                folder = Some(existing(&given)?);
            } else {
                return Err(format!("unknown argument {}\n{USAGE}", arg.display()));
            }
        }
        let has_console = is_fake && wants_console;
        let data = data_folder(is_fake)?;
        let server = if is_fake {
            fake_server(&data, has_console)
        } else {
            ServerArgs::new()
        };
        Ok(Self {
            folder,
            data,
            server,
            has_console,
            hold: None,
        })
    }

    pub fn wants(&self) -> Wants {
        match &self.folder {
            Some(folder) => Wants::Window {
                folder: Some(folder.clone()),
            },
            None => Wants::Front,
        }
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
