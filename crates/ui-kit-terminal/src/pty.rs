use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty::{self, Options, Shell};
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

pub const SCROLLBACK_LINES: usize = 10_000;

#[derive(Clone, Debug, Default)]
pub struct TerminalOptions {
    pub program: Option<String>,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
}

#[derive(Clone)]
pub(crate) struct Listener(UnboundedSender<Event>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let _ = self.0.unbounded_send(event);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Size {
    pub cols: usize,
    pub rows: usize,
    pub cell_width: f32,
    pub cell_height: f32,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

impl Size {
    pub const INITIAL: Size = Size {
        cols: 80,
        rows: 24,
        cell_width: 8.0,
        cell_height: 18.0,
    };

    pub fn window(self) -> WindowSize {
        let clamp = |v: usize| v.min(usize::from(u16::MAX)) as u16;
        WindowSize {
            num_lines: clamp(self.rows),
            num_cols: clamp(self.cols),
            cell_width: self.cell_width.round() as u16,
            cell_height: self.cell_height.round() as u16,
        }
    }
}

pub(crate) type SharedTerm = Arc<FairMutex<Term<Listener>>>;

pub(crate) struct Spawned {
    pub term: SharedTerm,
    pub sender: EventLoopSender,
    pub events: UnboundedReceiver<Event>,
}

pub(crate) fn spawn(options: &TerminalOptions, size: Size) -> io::Result<Spawned> {
    let (tx, events) = unbounded();
    let listener = Listener(tx);
    let config = Config {
        scrolling_history: SCROLLBACK_LINES,
        ..Config::default()
    };
    let term = Arc::new(FairMutex::new(Term::new(config, &size, listener.clone())));
    let (program, args) = match &options.program {
        Some(program) => (program.clone(), options.args.clone()),
        None => default_shell(),
    };
    let mut env = options.env.clone();
    env.entry("TERM".into())
        .or_insert_with(|| "xterm-256color".into());
    env.entry("COLORTERM".into())
        .or_insert_with(|| "truecolor".into());
    let pty_options = Options {
        shell: Some(Shell::new(program, args)),
        working_directory: options.cwd.clone(),
        drain_on_exit: true,
        env,
        ..Options::default()
    };
    let pty = tty::new(&pty_options, size.window(), 0)?;
    let event_loop = EventLoop::new(term.clone(), listener, pty, true, false)?;
    let sender = event_loop.channel();
    event_loop.spawn();
    Ok(Spawned {
        term,
        sender,
        events,
    })
}

#[cfg(windows)]
fn default_shell() -> (String, Vec<String>) {
    let on_path = |exe: &str| {
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(exe).is_file()))
    };
    let program = if on_path("pwsh.exe") {
        "pwsh.exe"
    } else {
        "powershell.exe"
    };
    (program.into(), vec!["-NoLogo".into()])
}

#[cfg(not(windows))]
fn default_shell() -> (String, Vec<String>) {
    (
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()),
        Vec::new(),
    )
}
