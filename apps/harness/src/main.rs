#![windows_subsystem = "windows"]

mod args;
mod desk;
mod files;
mod guard;
mod harness;
mod instance;
mod limits;
mod link;
mod links;
mod list;
#[cfg(target_os = "macos")]
mod macos;
mod pages;
mod process;
mod repository;
mod server;
mod state_file;
mod store;
mod symbols;
mod takeover;
mod terminal;
mod thread;

use args::Args;
use instance::Start;

fn keep_a_copy(args: &mut Args) {
    let ready = args
        .hold
        .as_ref()
        .map_or(Ok(()), |hold| takeover::ready(&args.data, hold));
    if let Err(refusal) = ready {
        drop(args.hold.take());
        refusal.tell(args.in_browser || args::wants_hidden());
        std::process::exit(1);
    }
}

fn main() {
    guard::run_if_asked();
    #[cfg(debug_assertions)]
    if std::env::args().nth(1).as_deref() == Some(link::types::FLAG) {
        link::types::print();
        return;
    }
    app_base::login_env::adopt();
    let mut args = match Args::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("{problem}");
            std::process::exit(2);
        }
    };
    args.hold = Some(match instance::start(&args.data, &args.wants()) {
        Start::First(held) => Ok(held),
        Start::Alone(note) => Err(note),
        Start::Asked => return,
    });
    keep_a_copy(&mut args);
    #[cfg(feature = "browser")]
    if args.in_browser {
        link::browser::run(args);
        return;
    }
    link::window::run(args, args::wants_hidden());
}
