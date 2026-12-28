mod copy;
mod folder;
mod refusal;
mod system;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

use crate::instance::Hold;
use crate::state_file;
use crate::store::conversation;
pub use refusal::Refusal;
pub use system::reached;

const MARK: &str = "before-web.json";
const LOOK: &str = "before-web.json.look";

type Free = fn(&Path) -> io::Result<Option<u64>>;

#[derive(Serialize)]
struct Mark {
    copy: Option<String>,
}

pub fn ready(data: &Path, hold: &Hold) -> Result<(), Refusal> {
    let is_marked = data.join(MARK).is_file();
    match hold {
        Err(_) if is_marked || !data.is_dir() => Ok(()),
        Err(note) => match folder::items(data) {
            Ok(items) if items.is_empty() => Ok(()),
            _ => Err(Refusal::NotHeld(note.clone())),
        },
        Ok(_) if is_marked && !looks_older(data)? => Ok(()),
        Ok(_) => keep(data, system::free),
    }
}

fn looks_older(data: &Path) -> Result<bool, Refusal> {
    has_older_threads(data).map_err(|e| Refusal::of_copy(Path::new(conversation::FILE), e))
}

fn has_older_threads(data: &Path) -> io::Result<bool> {
    let threads = data.join(conversation::FILE);
    if !threads.is_file() {
        return Ok(false);
    }
    let look = data.join(LOOK);
    let is_older = state_file::private_dir(&look)
        .and_then(|()| fs::copy(threads, look.join(conversation::FILE)))
        .and_then(|_| conversation::is_of_older_layout(&look).map_err(io::Error::other));
    let _ = fs::remove_dir_all(&look);
    is_older
}

fn keep(data: &Path, free: Free) -> Result<(), Refusal> {
    let items = folder::items(data)?;
    let copy = if items.is_empty() {
        None
    } else {
        Some(copy::kept(data, &items, free)?)
    };
    reached("copied");
    write_mark(data, &Mark { copy }).map_err(Refusal::of_mark)?;
    reached("marked");
    Ok(())
}

fn write_mark(data: &Path, mark: &Mark) -> io::Result<()> {
    let text = serde_json::to_string(mark)?;
    state_file::write(&data.join(MARK), &text)?;
    fs::File::open(data)?.sync_all()
}
