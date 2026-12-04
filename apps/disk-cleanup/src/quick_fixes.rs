//! Targeted cleanup for developer tools, independent of the drive scanner.
mod batch;
mod cache;
mod command;
mod jobs;
mod view;
mod window;

pub use jobs::QuickFixes;
pub use window::options;

use std::path::{Path, PathBuf};

#[derive(Clone)]
enum Target {
    Cache { home: PathBuf, paths: Vec<PathBuf> },
    Pnpm { home: PathBuf, store: PathBuf },
    Docker { host: String, kind: DockerKind },
}

#[derive(Clone, Copy)]
enum DockerKind {
    Images,
    BuildCache,
}

#[derive(Clone, Copy)]
enum Source {
    Cache(&'static [&'static str]),
    Pnpm,
    Docker(DockerKind),
    #[cfg(target_os = "macos")]
    Runtimes,
}

struct Category {
    title: &'static str,
    detail: &'static str,
    source: Source,
}

const NPM: &str = if cfg!(windows) {
    "AppData/Local/npm-cache/_cacache"
} else {
    ".npm/_cacache"
};
const NUGET_HTTP: &str = if cfg!(windows) {
    "AppData/Local/NuGet/v3-cache"
} else {
    ".local/share/NuGet/v3-cache"
};

const CATEGORIES: &[Category] = &[
    Category {
        title: "Docker images",
        detail: "Dangling images. A local image without a registry copy may need to be rebuilt.",
        source: Source::Docker(DockerKind::Images),
    },
    Category {
        title: "Docker build cache",
        detail: "Dangling build cache. Future builds may take longer after clearing it.",
        source: Source::Docker(DockerKind::BuildCache),
    },
    #[cfg(target_os = "macos")]
    Category {
        title: "iOS Simulator cache",
        detail: "Generated simulator cache. Quit Simulator before clearing.",
        source: Source::Cache(&["Library/Developer/CoreSimulator/Caches"]),
    },
    #[cfg(target_os = "macos")]
    Category {
        title: "iOS simulator runtimes",
        detail: "See sizes and remove runtimes in Xcode Settings › Components.",
        source: Source::Runtimes,
    },
    #[cfg(target_os = "macos")]
    Category {
        title: "Xcode Derived Data",
        detail: "Generated build data and indexes. Quit Xcode before clearing.",
        source: Source::Cache(&["Library/Developer/Xcode/DerivedData"]),
    },
    Category {
        title: "npm cache",
        detail: "Downloaded packages and registry responses.",
        source: Source::Cache(&[NPM]),
    },
    Category {
        title: "Bun cache",
        detail: "Downloaded packages and Bun’s shared install cache.",
        source: Source::Cache(&[".bun/install/cache"]),
    },
    Category {
        title: "pnpm store",
        detail: "Prunes unreferenced packages. Shared files may reduce the space recovered.",
        source: Source::Pnpm,
    },
    Category {
        title: "Cargo registry cache",
        detail: "Downloaded and extracted crates.",
        source: Source::Cache(&[".cargo/registry/cache", ".cargo/registry/src"]),
    },
    Category {
        title: "NuGet caches",
        detail: "Downloaded packages and HTTP responses.",
        source: Source::Cache(&[".nuget/packages", NUGET_HTTP]),
    },
];

struct Finding {
    usage: String,
    error: Option<String>,
    target: Option<Target>,
}

impl Finding {
    fn unavailable(error: impl Into<String>) -> Self {
        Self {
            usage: "Unavailable".into(),
            error: Some(error.into()),
            target: None,
        }
    }

    fn measured(usage: String, target: Option<Target>) -> Self {
        Self {
            usage,
            error: None,
            target,
        }
    }
}

impl Source {
    fn inspect(self) -> Finding {
        let home = std::env::home_dir().and_then(|path| path.canonicalize().ok());
        match self {
            Self::Docker(kind) => docker(home.as_deref(), kind),
            #[cfg(target_os = "macos")]
            Self::Runtimes => match command::ios_runtimes() {
                Ok(count) => Finding::measured(format!("{count} available"), None),
                Err(error) => Finding::unavailable(error.to_string()),
            },
            _ => match home {
                Some(home) => match self {
                    Self::Cache(paths) => cache::inspect(&home, paths),
                    Self::Pnpm => pnpm(&home),
                    _ => unreachable!(),
                },
                None => Finding::unavailable("Could not find the home folder."),
            },
        }
    }
}

fn pnpm(home: &Path) -> Finding {
    let store = match command::pnpm_store(home) {
        Ok(store) => store,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Finding::unavailable("Could not find pnpm.");
        }
        Err(error) => return Finding::unavailable(error.to_string()),
    };
    match cache::size(&store) {
        Ok(bytes) => Finding::measured(
            crate::ops::format_size(bytes),
            (bytes > 0).then(|| Target::Pnpm {
                home: home.to_owned(),
                store,
            }),
        ),
        Err(error) => Finding::unavailable(error.to_string()),
    }
}

fn docker(home: Option<&Path>, kind: DockerKind) -> Finding {
    let Some(host) = command::docker_host(home) else {
        return Finding::unavailable("Could not locate the local Docker socket.");
    };
    let usage = match command::docker(
        &host,
        &[
            "system",
            "df",
            "--format",
            "{{.Type}}|{{.Size}}|{{.Reclaimable}}",
        ],
    ) {
        Ok(usage) => usage,
        Err(error) => return Finding::unavailable(error.to_string()),
    };
    let name = match kind {
        DockerKind::Images => "Images",
        DockerKind::BuildCache => "Build Cache",
    };
    let Some((_, total, reclaimable)) = usage.lines().find_map(|line| {
        let mut fields = line.split('|').map(str::trim);
        let section = fields.next()?;
        let total = fields.next()?;
        let reclaimable = fields.next()?;
        (section == name).then_some((section, total, reclaimable))
    }) else {
        return Finding::unavailable("Docker did not report usage for this category.");
    };
    let (size, enabled) = match kind {
        DockerKind::Images => match command::docker(
            &host,
            &["image", "ls", "--filter", "dangling=true", "--quiet"],
        ) {
            Ok(ids) => {
                let count = ids.lines().count();
                (format!("{total} total · {count} dangling"), count > 0)
            }
            Err(error) => return Finding::unavailable(error.to_string()),
        },
        DockerKind::BuildCache => (
            format!("{reclaimable} reclaimable"),
            reclaimable
                .split_whitespace()
                .next()
                .is_some_and(|size| !matches!(size, "0B" | "0")),
        ),
    };
    Finding::measured(size, enabled.then_some(Target::Docker { host, kind }))
}

impl Target {
    fn clean(&self) -> Result<(), String> {
        match self {
            Self::Cache { home, paths } => cache::clean(home, paths),
            Self::Pnpm { home, store } => {
                let current = command::pnpm_store(home).map_err(|err| err.to_string())?;
                if current != *store {
                    return Err("The pnpm store changed. Check disk usage again.".into());
                }
                command::pnpm(home, &["store", "prune"])
                    .map(|_| ())
                    .map_err(|err| err.to_string())
            }
            Self::Docker { host, kind } => {
                let group = match kind {
                    DockerKind::Images => "image",
                    DockerKind::BuildCache => "builder",
                };
                command::docker(host, &[group, "prune", "--force"])
                    .map(|_| ())
                    .map_err(|err| err.to_string())
            }
        }
    }
}
