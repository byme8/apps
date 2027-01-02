use std::convert::Infallible;
use std::io;
use std::pin::pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use flume::{Receiver, Sender};
use futures::future::select;

use super::events::{ClientEvent, End};
use super::line::{Hearing, line};
use super::outbox::{Outbox, Put, outbox};
use super::reach::{self, Missed, Reached};
use super::{Ourselves, QUESTION_LIMIT, within};
use crate::seal::{Address, Invitation, PublicKey};
use crate::wire::{self, FromClient, FromHost, Hello, Versions};

const AFTER_THE_QUESTION: Duration = Duration::from_secs(5);
const WELCOME_LIMIT: Duration = Duration::from_secs(10);
const FIRST_PAUSE: Duration = Duration::from_millis(500);
const LAST_PAUSE: Duration = Duration::from_secs(30);
const PAUSE_WHILE_ASKED: Duration = Duration::from_secs(2);
const GOOD_LIFE: Duration = Duration::from_secs(10);

pub enum Target {
    Pair(Invitation),
    Known {
        host: PublicKey,
        addresses: Vec<Address>,
    },
}

#[derive(Clone, Default)]
struct Way(Arc<Mutex<Option<Outbox>>>);

impl Way {
    fn lock(&self) -> MutexGuard<'_, Option<Outbox>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Client {
    way: Way,
    wake: Sender<()>,
    _stop: Sender<Infallible>,
}

impl Client {
    pub fn start(
        ourselves: Ourselves,
        target: Target,
        tell: impl Fn(ClientEvent) + Send + 'static,
    ) -> io::Result<Self> {
        let way = Way::default();
        let (wake, woken) = flume::bounded(1);
        let (stop, stopped) = flume::bounded::<Infallible>(0);
        let (host, addresses, invitation) = match target {
            Target::Pair(invitation) => {
                let addresses = invitation.addresses().to_vec();
                (invitation.host(), addresses, Some(invitation))
            }
            Target::Known { host, addresses } => (host, addresses, None),
        };
        let trying = Trying {
            ourselves,
            host,
            addresses,
            tell,
            way: way.clone(),
            woken,
            asked_until: None,
        };
        thread::Builder::new()
            .name("remote client".into())
            .spawn(move || {
                async_io::block_on(select(
                    pin!(stopped.recv_async()),
                    pin!(trying.run(invitation)),
                ));
            })?;
        Ok(Self {
            way,
            wake,
            _stop: stop,
        })
    }

    pub fn send(&self, message: &FromClient) -> bool {
        let mut way = self.way.lock();
        let put = way.as_ref().map(|outbox| outbox.put(message));
        if put == Some(Put::Full) {
            *way = None;
        }
        put == Some(Put::Waiting)
    }

    pub fn try_now(&self) {
        let _ = self.wake.try_send(());
    }
}

struct Trying<T> {
    ourselves: Ourselves,
    host: PublicKey,
    addresses: Vec<Address>,
    tell: T,
    way: Way,
    woken: Receiver<()>,
    asked_until: Option<Instant>,
}

enum Talked {
    Ended(End),
    Lost { lived: Duration },
}

impl<T: Fn(ClientEvent)> Trying<T> {
    async fn run(mut self, invitation: Option<Invitation>) {
        let end = self.try_on(invitation).await;
        (self.tell)(ClientEvent::Ended(end));
    }

    async fn try_on(&mut self, invitation: Option<Invitation>) -> End {
        let mut pause = FIRST_PAUSE;
        if let Some(invitation) = invitation {
            (self.tell)(ClientEvent::Connecting);
            let reached = match reach::pair(&self.ourselves.key, &invitation).await {
                Ok(reached) => reached,
                Err(Missed::Unreachable) => return End::Unreachable,
                Err(Missed::Refused | Missed::Unpaired) => return End::LinkRefused,
            };
            self.asked_until = Some(Instant::now() + QUESTION_LIMIT + AFTER_THE_QUESTION);
            let digits = reached.session.digits();
            (self.tell)(ClientEvent::Waiting { digits });
            if let Talked::Ended(end) = self.talk(reached).await {
                return end;
            }
            self.pause(&mut pause).await;
        }
        loop {
            let asked_until = self.asked_until;
            if asked_until.is_none() {
                (self.tell)(ClientEvent::Connecting);
            }
            let is_last = asked_until.is_some_and(|until| Instant::now() >= until);
            match reach::known(&self.ourselves.key, &self.host, &self.addresses).await {
                Ok(reached) => match self.talk(reached).await {
                    Talked::Ended(end) => return end,
                    Talked::Lost { lived } if lived >= GOOD_LIFE => pause = FIRST_PAUSE,
                    Talked::Lost { .. } if is_last && self.asked_until.is_some() => {
                        return End::Broken;
                    }
                    Talked::Lost { .. } => {}
                },
                Err(Missed::Unpaired) if asked_until.is_none() => return End::Unpaired,
                Err(Missed::Unpaired) if is_last => return End::NotLetIn,
                Err(_) if is_last => return End::Broken,
                Err(_) => {}
            }
            self.pause(&mut pause).await;
        }
    }

    async fn pause(&self, pause: &mut Duration) {
        let longest = if self.asked_until.is_some() {
            PAUSE_WHILE_ASKED
        } else {
            (self.tell)(ClientEvent::Offline);
            LAST_PAUSE
        };
        let is_woken = within(*pause, self.woken.recv_async()).await.is_some();
        *pause = if is_woken {
            FIRST_PAUSE
        } else {
            (*pause * 2).min(longest)
        };
    }

    async fn talk(&mut self, reached: Reached) -> Talked {
        let Reached {
            socket,
            session,
            address,
        } = reached;
        let (outbox, queue) = outbox();
        outbox.put(&FromClient::Hello(Hello {
            versions: Versions::OURS,
            name: self.ourselves.name.clone(),
            device: self.ourselves.device,
        }));
        let (speaking, hearing) = line(socket, session, queue);
        let mut live_since = None;
        let mut end = None;
        let listening = async {
            end = self.listen(hearing, outbox, address, &mut live_since).await;
        };
        select(pin!(speaking.run()), pin!(listening)).await;
        *self.way.lock() = None;
        let lived = live_since.map_or(Duration::ZERO, |since: Instant| since.elapsed());
        end.map_or(Talked::Lost { lived }, Talked::Ended)
    }

    async fn listen(
        &mut self,
        mut hearing: Hearing,
        outbox: Outbox,
        address: Address,
        live_since: &mut Option<Instant>,
    ) -> Option<End> {
        let limit = match self.asked_until {
            Some(until) => until.saturating_duration_since(Instant::now()) + WELCOME_LIMIT,
            None => WELCOME_LIMIT,
        };
        let first = within(limit, hearing.next_short()).await??;
        let welcome = match wire::read(&first).ok()? {
            FromHost::Welcome(welcome) => welcome,
            FromHost::NotLetIn {} => return Some(End::NotLetIn),
            _ => return None,
        };
        if let Err(outdated) = Versions::OURS.agree(welcome.versions) {
            let sentence = outdated.sentence(&self.ourselves.name, &welcome.name);
            return Some(End::Outdated(sentence));
        }
        self.asked_until = None;
        self.addresses.retain(|other| *other != address);
        self.addresses.insert(0, address.clone());
        *live_since = Some(Instant::now());
        *self.way.lock() = Some(outbox);
        (self.tell)(ClientEvent::Live { welcome, address });
        while let Some(message) = hearing.next().await {
            match wire::read(&message) {
                Ok(message) => (self.tell)(ClientEvent::Said(message)),
                Err(unreadable) => eprintln!("remote host: {unreadable}"),
            }
        }
        None
    }
}
