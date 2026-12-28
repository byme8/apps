#[cfg(target_os = "macos")]
mod pty;
#[cfg(target_os = "macos")]
mod screen;
#[cfg(target_os = "macos")]
mod shell;
#[cfg(target_os = "macos")]
mod snapshot;
#[cfg(target_os = "macos")]
mod tail;
#[cfg(all(test, target_os = "macos"))]
mod tests;
#[cfg(target_os = "macos")]
mod viewer;
#[cfg(target_os = "macos")]
mod work;

use std::io;
use std::path::Path;
use std::sync::Arc;

use flume::Sender;
use polling::Poller;

use crate::guard::Guard;

pub type SendBytes = Box<dyn Fn(Vec<u8>) -> bool + Send>;
pub type Tell = Box<dyn Fn(Told) + Send>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    Ended,
    Copy(String),
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Order {
    Input(Vec<u8>),
    Size {
        cols: u16,
        rows: u16,
    },
    Watch {
        cols: u16,
        rows: u16,
        send: SendBytes,
    },
    Taken {
        view: u32,
        bytes: usize,
    },
    Unwatch,
    End,
}

pub struct Terminal {
    orders: Sender<Order>,
    wake: Arc<Poller>,
    guard: Option<Guard>,
}

impl Terminal {
    #[cfg(target_os = "macos")]
    pub fn spawn(folder: &Path, tell: Tell) -> io::Result<Self> {
        let wake = Arc::new(Poller::new()?);
        let (orders, taken) = flume::unbounded();
        let (shell, guard) = work::start(folder)?;
        let own = work::Own {
            orders: taken,
            wake: wake.clone(),
            tell,
        };
        crate::desk::aside("terminal", move || work::follow(shell, own));
        Ok(Self {
            orders,
            wake,
            guard: Some(guard),
        })
    }

    #[cfg(not(target_os = "macos"))]
    pub fn spawn(_: &Path, _: Tell) -> io::Result<Self> {
        let why = "this version of Harness has no terminal for this system";
        Err(io::Error::new(io::ErrorKind::Unsupported, why))
    }

    pub fn order(&self, order: Order) {
        if self.orders.send(order).is_ok() {
            let _ = self.wake.notify();
        }
    }

    pub fn take_guard(&mut self) -> Option<Guard> {
        self.guard.take()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.order(Order::End);
    }
}
