use std::path::{Path, PathBuf};

use crate::process;

type Version = [u32; 2];

struct Known {
    name: &'static str,
    program: &'static str,
    minimum: Version,
}

const KNOWN: [Known; 2] = [
    Known {
        name: "Bun",
        program: "bun",
        minimum: [1, 4],
    },
    Known {
        name: "Node",
        program: "node",
        minimum: [26, 0],
    },
];

pub const INSTALL_COMMAND: &str = if cfg!(target_os = "macos") {
    "brew install oven-sh/bun/bun"
} else if cfg!(windows) {
    r#"powershell -c "irm bun.sh/install.ps1 | iex""#
} else {
    "curl -fsSL https://bun.sh/install | bash"
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runtime {
    pub name: &'static str,
    pub path: PathBuf,
    pub version: Option<String>,
    minimum: Version,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Survey {
    pub found: Vec<Runtime>,
}

impl Runtime {
    fn new_enough(&self) -> bool {
        let version = self.version.as_deref().and_then(parse);
        version.is_some_and(|version| version >= self.minimum)
    }

    fn shortfall(&self) -> String {
        let (name, minimum) = (self.name, shown(self.minimum));
        match &self.version {
            Some(version) => {
                format!("{name} {version} is installed, {minimum} or newer is needed.")
            }
            None => {
                format!("{name} did not report its version, {minimum} or newer is needed.")
            }
        }
    }
}

impl Survey {
    pub fn chosen(&self) -> Option<&Runtime> {
        self.found.iter().find(|runtime| runtime.new_enough())
    }

    pub fn shortfall(&self) -> String {
        if self.found.is_empty() {
            let needed =
                KNOWN.map(|known| format!("{} {} or newer", known.name, shown(known.minimum)));
            return format!("Neither {} was found on your PATH.", needed.join(" nor "));
        }
        let lacking: Vec<String> = self.found.iter().map(Runtime::shortfall).collect();
        lacking.join(" ")
    }
}

pub fn survey() -> Survey {
    let found = KNOWN.iter().filter_map(|known| {
        let path = on_path(known.program)?;
        Some(Runtime {
            name: known.name,
            version: version_of(&path),
            path,
            minimum: known.minimum,
        })
    });
    Survey {
        found: found.collect(),
    }
}

fn shown([major, minor]: Version) -> String {
    if minor == 0 {
        major.to_string()
    } else {
        format!("{major}.{minor}")
    }
}

fn on_path(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(&file))
        .find(|candidate| is_program(candidate))
        .and_then(|found| std::path::absolute(found).ok())
}

#[cfg(unix)]
fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_program(path: &Path) -> bool {
    path.is_file()
}

fn version_of(program: &Path) -> Option<String> {
    let out = process::program(program).arg("--version").output().ok()?;
    let said = String::from_utf8_lossy(&out.stdout);
    let version = said.trim().trim_start_matches('v');
    parse(version).map(|_| version.to_string())
}

fn parse(version: &str) -> Option<Version> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    Some([parts.next()??, parts.next()??])
}
