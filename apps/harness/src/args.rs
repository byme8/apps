use std::ffi::OsString;
use std::path::{Path, PathBuf};

use app_base::app_dirs;

use crate::instance::{Hold, Wants};
use crate::thread::ThreadId;

const FAKE: &str = "--fake";
const CONSOLE: &str = "--console";
const NO_CONSOLE: &str = "--no-console";
const THREAD: &str = "--thread";
const SHARE: &str = "--share";
const BROWSER: &str = "--browser";
const HIDDEN: &str = "--hidden";
#[cfg(debug_assertions)]
const LIVE: &str = "--live";
const DATA: &str = "HARNESS_DATA_DIR";
const DATA_FOLDER: &str = "harness";
const FAKE_FOLDER: &str = "fake";
const SESSIONS_FOLDER: &str = "sessions";
const SCENARIOS: &str = "HARNESS_SCENARIOS";
const WORKER_WAIT: &str = "HARNESS_WORKER_WAIT_MS";
const RUNS_FOLDER: &str = "runs";
const SCENARIOS_IN_TREE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/server/scenarios");
const USAGE: &str = "usage: aharness [--folder <path>] [--fake [--no-console] [--share <file>]]";

pub type ServerArgs = Vec<OsString>;

pub const CAN_HIDE: bool = cfg!(all(debug_assertions, target_os = "macos"));

pub fn wants_hidden() -> bool {
    CAN_HIDE && std::env::args_os().any(|arg| arg == HIDDEN)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoteArgs {
    pub share_to: Option<PathBuf>,
    pub may_use_keychain: bool,
}

pub struct Args {
    pub folder: Option<PathBuf>,
    pub thread: Option<ThreadId>,
    pub in_browser: bool,
    pub data: PathBuf,
    pub server: ServerArgs,
    pub has_console: bool,
    pub hold: Option<Hold>,
    pub remote: RemoteArgs,
    #[cfg(debug_assertions)]
    pub live: Option<PathBuf>,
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

fn run_args(data: &Path) -> ServerArgs {
    let mut server = vec!["--runs".into(), data.join(RUNS_FOLDER).into_os_string()];
    if let Some(wait) = std::env::var_os(WORKER_WAIT).filter(|_| cfg!(debug_assertions)) {
        server.extend(["--run-wait".into(), wait]);
    }
    server
}

fn has_chosen_data() -> bool {
    std::env::var_os(DATA).is_some_and(|chosen| !chosen.is_empty())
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
        let mut thread = None;
        let mut in_browser = false;
        let mut is_fake = false;
        let mut wants_console = true;
        let mut share_to = None;
        #[cfg(debug_assertions)]
        let mut live = None;
        while let Some(arg) = args.next() {
            #[cfg(debug_assertions)]
            if arg == LIVE {
                live = Some(existing(&args.next().map(PathBuf::from).ok_or(USAGE)?)?);
                continue;
            }
            if arg == FAKE {
                is_fake = true;
            } else if arg == NO_CONSOLE {
                wants_console = false;
            } else if arg == SHARE {
                share_to = Some(args.next().map(PathBuf::from).ok_or(USAGE)?);
            } else if arg == BROWSER && cfg!(feature = "browser") {
                in_browser = true;
            } else if arg == HIDDEN && CAN_HIDE {
            } else if arg == THREAD && cfg!(debug_assertions) {
                let given = args.next().and_then(|id| id.to_str()?.parse().ok());
                thread = Some(ThreadId(given.ok_or(USAGE)?));
            } else if arg == "--folder" {
                let given = args.next().map(PathBuf::from).ok_or(USAGE)?;
                folder = Some(existing(&given)?);
            } else {
                return Err(format!("unknown argument {}\n{USAGE}", arg.display()));
            }
        }
        if share_to.is_some() && !is_fake {
            return Err(format!("{SHARE} needs {FAKE}\n{USAGE}"));
        }
        let has_console = is_fake && wants_console;
        let data = data_folder(is_fake)?;
        let mut server = run_args(&data);
        if is_fake {
            server.extend(fake_server(&data, has_console));
        }
        Ok(Self {
            folder,
            thread,
            in_browser,
            data,
            server,
            has_console,
            hold: None,
            remote: RemoteArgs {
                share_to,
                may_use_keychain: !is_fake && !has_chosen_data(),
            },
            #[cfg(debug_assertions)]
            live,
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
