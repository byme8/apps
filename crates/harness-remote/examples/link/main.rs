mod byhand;
mod client;
mod facts;
mod files;
mod host;
mod process;
mod proxy;
mod story;
mod strangers;
mod talk;

use std::error::Error;
use std::path::Path;

pub type Shown<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Shown {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["host", folder, port, ref at @ ..] => host::run(Path::new(folder), port.parse()?, at),
        ["client", folder, name] => client::run(Path::new(folder), name),
        [] => story::tell(),
        _ => Err(
            "link | link host <folder> <port> <address>... | link client <folder> <name>".into(),
        ),
    }
}
