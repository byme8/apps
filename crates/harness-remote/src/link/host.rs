use std::collections::HashSet;
use std::convert::Infallible;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::pin::pin;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use async_io::{Async, Timer};
use flume::{Receiver, Sender};
use futures::future::{Either, select};

use super::Ourselves;
use super::events::HostEvent;
use super::guest::{Guest, Hosting};
use super::near::is_near;
use super::room::Room;
use super::socket::Wire;
use crate::seal::{Address, BadLink, Invitation, PublicKey};
use crate::wire::{FromHost, Id, Versions, Welcome};

const AFTER_ERROR: Duration = Duration::from_millis(200);

pub struct Host {
    hosting: Arc<Hosting>,
    stop: Option<Sender<Infallible>>,
    accepting: Option<JoinHandle<()>>,
}

impl Host {
    pub fn start(
        listener: TcpListener,
        ourselves: Ourselves,
        run: Id,
        paired: HashSet<PublicKey>,
        tell: impl Fn(HostEvent) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let welcome = Welcome {
            versions: Versions::OURS,
            run,
            name: ourselves.name.clone(),
            device: ourselves.device,
        };
        let hosting = Arc::new(Hosting {
            ourselves,
            room: Room::new(welcome, paired),
            tell: Box::new(tell),
        });
        let listener = Async::new(listener)?;
        let (stop, stopped) = flume::bounded(0);
        let guests = hosting.clone();
        let accepting = thread::Builder::new()
            .name("remote host".into())
            .spawn(move || async_io::block_on(accept(listener, stopped, guests)))?;
        Ok(Self {
            hosting,
            stop: Some(stop),
            accepting: Some(accepting),
        })
    }

    pub fn invite(&self, addresses: Vec<Address>) -> Result<Invitation, BadLink> {
        let Hosting {
            ourselves, room, ..
        } = &*self.hosting;
        room.invite(&ourselves.key, addresses)
    }

    pub fn withdraw(&self) {
        self.hosting.room.withdraw();
    }

    pub fn is_inviting(&self) -> bool {
        self.hosting.room.is_inviting()
    }

    #[must_use = "the device is to be saved when this is true"]
    pub fn let_in(&self, question: u64) -> bool {
        self.hosting.room.let_in(question)
    }

    pub fn turn_away(&self, question: u64) {
        self.hosting.room.turn_away(question);
    }

    pub fn send(&self, link: u64, message: &FromHost) -> bool {
        self.hosting.room.send(link, message)
    }

    pub fn waiting(&self, link: u64) -> usize {
        self.hosting.room.waiting(link)
    }

    pub fn unpair(&self, key: &PublicKey) {
        self.hosting.room.unpair(key);
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.stop = None;
        if let Some(accepting) = self.accepting.take() {
            let _ = accepting.join();
        }
        self.hosting.room.clear();
    }
}

async fn accept(listener: Async<TcpListener>, stop: Receiver<Infallible>, hosting: Arc<Hosting>) {
    let mut stop = pin!(stop.recv_async());
    loop {
        let accepted = match select(stop.as_mut(), pin!(listener.accept())).await {
            Either::Left(_) => return,
            Either::Right((accepted, _)) => accepted,
        };
        if let Ok((stream, from)) = accepted {
            let ours = stream.get_ref().local_addr();
            if ours.is_ok_and(|ours| is_near(from.ip(), ours.ip())) {
                welcome_guest(stream, from, &hosting);
            }
        } else if let Either::Left(_) = select(stop.as_mut(), Timer::after(AFTER_ERROR)).await {
            return;
        }
    }
}

fn welcome_guest(stream: Wire, from: SocketAddr, hosting: &Arc<Hosting>) {
    let (number, stop) = hosting.room.admit(from.ip());
    let guest = Guest::new(hosting.clone(), number);
    let started = thread::Builder::new()
        .name("remote guest".into())
        .spawn(move || guest.serve(stream, stop));
    if started.is_err() {
        hosting.room.leave(number);
    }
}
