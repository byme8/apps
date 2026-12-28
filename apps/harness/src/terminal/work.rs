use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::Child;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flume::Receiver;
use polling::os::kqueue::{PollerKqueueExt, Process, ProcessOps};
use polling::{Event, Events, PollMode, Poller};

use super::pty::{Pty, Size};
use super::screen::{Said, Screen};
use super::viewer::Viewer;
use super::{Order, SendBytes, Tell, Told, shell};
use crate::guard::Guard;

const LARGEST_READ: usize = 64 * 1024;
const OF_PTY: usize = 1;
const OF_SHELL: usize = 2;

pub struct Shell {
    child: Child,
    pty: Pty,
}

pub struct Own {
    pub orders: Receiver<Order>,
    pub wake: Arc<Poller>,
    pub tell: Tell,
}

fn hang_up(child: &Child) {
    // SAFETY: kill takes plain integers; the child is not collected yet, so the id is still its own.
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGHUP) };
}

pub fn start(folder: &Path) -> io::Result<(Shell, Guard)> {
    let (pty, user_side) = Pty::open(Size::FIRST)?;
    let mut child = shell::command(folder, user_side)?.spawn()?;
    match Guard::over_shell(child.id()) {
        Ok(guard) => Ok((Shell { child, pty }, guard)),
        Err(reason) => {
            hang_up(&child);
            drop(pty);
            let _ = child.wait();
            let why = format!("the guard that ends it with Harness did not start: {reason}");
            Err(io::Error::other(why))
        }
    }
}

pub fn follow(shell: Shell, own: Own) {
    let mut work = Work::new(shell, own);
    let has_ended = work.follow().unwrap_or(true);
    let Work {
        shell: Shell { mut child, pty },
        own,
        ..
    } = work;
    let _ = own.wake.delete(pty.file());
    if has_ended {
        (own.tell)(Told::Ended);
    }
    hang_up_and_wait(&mut child, pty);
}

fn hang_up_and_wait(child: &mut Child, pty: Pty) {
    if !matches!(child.try_wait(), Ok(Some(_))) {
        hang_up(child);
    }
    drop(pty);
    let _ = child.wait();
}

struct Work {
    shell: Shell,
    own: Own,
    screen: Screen,
    input: Vec<u8>,
    viewer: Option<Viewer>,
    views: u32,
    is_silent: bool,
}

impl Work {
    fn new(shell: Shell, own: Own) -> Self {
        Self {
            shell,
            own,
            screen: Screen::new(Size::FIRST),
            input: Vec::new(),
            viewer: None,
            views: 0,
            is_silent: false,
        }
    }

    fn follow(&mut self) -> io::Result<bool> {
        let mut events = Events::new();
        let mut buffer = vec![0; LARGEST_READ];
        // SAFETY: the file and the child outlive this registration; `follow` deletes the file's before it closes it.
        unsafe {
            self.own
                .wake
                .add(self.shell.pty.file(), Event::none(OF_PTY))?;
            let ends = Process::new(&self.shell.child, ProcessOps::Exit);
            self.own
                .wake
                .add_filter(ends, OF_SHELL, PollMode::Oneshot)?;
        }
        while self.shell.child.try_wait()?.is_none() {
            if !self.take_orders() {
                return Ok(false);
            }
            self.write();
            let wanted = Event::new(OF_PTY, self.reads(), !self.input.is_empty());
            self.own.wake.modify(self.shell.pty.file(), wanted)?;
            events.clear();
            self.own.wake.wait(&mut events, self.longest_wait())?;
            if events
                .iter()
                .any(|event| event.key == OF_PTY && event.readable)
            {
                self.read(&mut buffer);
            }
            if events.iter().any(|event| event.key == OF_SHELL) {
                return Ok(true);
            }
            self.on_time();
        }
        Ok(true)
    }

    fn reads(&self) -> bool {
        !self.is_silent && self.viewer.as_ref().is_none_or(Viewer::takes_more)
    }

    fn longest_wait(&self) -> Option<Duration> {
        let piece = self.viewer.as_ref().and_then(Viewer::due);
        let next = self.screen.held_until().into_iter().chain(piece).min()?;
        Some(next.saturating_duration_since(Instant::now()))
    }

    fn on_time(&mut self) {
        let now = Instant::now();
        if self.screen.held_until().is_some_and(|due| now >= due) {
            self.screen.show_held();
            self.answer();
        }
        if let Some(viewer) = &mut self.viewer {
            viewer.tick(now);
        }
        if self.viewer.as_ref().is_some_and(Viewer::is_gone) {
            self.viewer = None;
        }
    }

    fn take_orders(&mut self) -> bool {
        while let Ok(order) = self.own.orders.try_recv() {
            match order {
                Order::Input(bytes) => self.input.extend(bytes),
                Order::Size { cols, rows } => self.resize(Size::new(cols, rows)),
                Order::Watch { cols, rows, send } => {
                    self.resize(Size::new(cols, rows));
                    self.watch(send);
                }
                Order::Taken { view, bytes } => {
                    let viewer = self.viewer.as_mut();
                    if viewer.is_some_and(|viewer| viewer.taken(view, bytes, Instant::now())) {
                        self.show_whole();
                    }
                }
                Order::Unwatch => self.viewer = None,
                Order::End => return false,
            }
        }
        true
    }

    fn resize(&mut self, size: Size) {
        if self.screen.size() != size {
            self.screen.resize(size);
            self.shell.pty.resize(size);
        }
    }

    fn watch(&mut self, send: SendBytes) {
        self.viewer = Some(Viewer::new(send));
        self.show_whole();
    }

    fn show_whole(&mut self) {
        let content = self.screen.whole();
        self.answer();
        self.views += 1;
        if let Some(viewer) = &mut self.viewer {
            viewer.show_whole(self.views, &content, Instant::now());
        }
        if self.screen.is_full_screen() {
            let size = self.screen.size();
            self.shell.pty.resize(size.less_a_row());
            self.shell.pty.resize(size);
        }
    }

    fn read(&mut self, buffer: &mut [u8]) {
        let mut count = 0;
        while count < buffer.len() {
            match self.shell.pty.read(&mut buffer[count..]) {
                Ok(0) => {
                    self.is_silent = true;
                    break;
                }
                Ok(more) => count += more,
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => {
                    self.is_silent = error.kind() != ErrorKind::WouldBlock;
                    break;
                }
            }
        }
        let bytes = &buffer[..count];
        self.screen.follow(bytes);
        if let Some(viewer) = &mut self.viewer {
            viewer.add(bytes, Instant::now());
        }
        self.answer();
    }

    fn write(&mut self) {
        while !self.input.is_empty() {
            match self.shell.pty.write(&self.input) {
                Ok(count @ 1..) => drop(self.input.drain(..count)),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => return,
                _ => self.input.clear(),
            }
        }
    }

    fn answer(&mut self) {
        for said in self.screen.said() {
            match said {
                Said::Answer(text) => self.input.extend(text.into_bytes()),
                Said::Copy(text) => (self.own.tell)(Told::Copy(text)),
            }
        }
    }
}
