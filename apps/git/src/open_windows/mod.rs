mod ask;
mod listen;
mod turn;

#[cfg(test)]
mod tests;

use std::fs::{DirBuilder, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use ask::shown_elsewhere;
pub use listen::{Listening, listen};
pub use turn::wait_for_turn;

const FOLDER: &str = "windows";
const PLACE: &str = "json";
const VERSION: u32 = 1;
const LONGEST_LINE: u64 = 64 * 1024;
const REPLY_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wants {
    pub root: PathBuf,
    pub shows_changes: bool,
    pub select: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Request {
    version: u32,
    token: String,
    wants: Wants,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Reply {
    Shown,
    NotHere,
}

#[derive(Serialize, Deserialize)]
struct Place {
    program: PathBuf,
    port: u16,
    token: String,
}

fn own_program() -> Option<PathBuf> {
    std::env::current_exe().ok()?.canonicalize().ok()
}

fn places(state_dir: &Path) -> PathBuf {
    state_dir.join(FOLDER)
}

fn private_dir(folder: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

fn private_file(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}
