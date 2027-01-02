use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use flume::Receiver;
use futures::future::select;
use futures::{FutureExt, select_biased};

use super::events::HostEvent;
use super::line::{Hearing, line};
use super::room::{Entry, Proven, Room};
use super::socket::{Socket, Wire};
use super::{HANDSHAKE_LIMIT, Ourselves, QUESTION_LIMIT, within};
use crate::seal::Answer;
use crate::wire;

const CLOSE_LIMIT: Duration = Duration::from_secs(3);

pub type TellHost = Box<dyn Fn(HostEvent) + Send + Sync>;

pub struct Hosting {
    pub ourselves: Ourselves,
    pub room: Room,
    pub tell: TellHost,
}

pub struct Guest {
    pub hosting: Arc<Hosting>,
    pub number: u64,
    is_invitation_used: Cell<bool>,
    last_word: RefCell<Option<HostEvent>>,
}

impl Guest {
    pub fn new(hosting: Arc<Hosting>, number: u64) -> Self {
        Self {
            hosting,
            number,
            is_invitation_used: Cell::new(false),
            last_word: RefCell::new(None),
        }
    }

    pub fn serve(self, stream: Wire, stop: Receiver<Infallible>) {
        async_io::block_on(async {
            let talk = pin!(self.talk(stream));
            select(pin!(stop.recv_async()), talk).await;
        });
        self.hosting.room.leave(self.number);
        self.tell_invitation_used();
        if let Some(last) = self.last_word.take() {
            (self.hosting.tell)(last);
        }
    }

    fn tell_invitation_used(&self) {
        if self.is_invitation_used.take() {
            (self.hosting.tell)(HostEvent::InvitationUsed);
        }
    }

    fn tell(&self, event: HostEvent, last: HostEvent) {
        *self.last_word.borrow_mut() = Some(last);
        (self.hosting.tell)(event);
    }

    async fn talk(&self, stream: Wire) -> Option<()> {
        let (socket, proven) = within(HANDSHAKE_LIMIT, self.shake_hands(stream)).await??;
        self.tell_invitation_used();
        let Proven {
            session,
            key,
            hello,
            queue,
            entry,
        } = proven;
        let digits = session.digits();
        let (speaking, mut hearing) = line(socket, session, queue);
        let mut speaking = pin!(speaking.run().fuse());
        let question = self.number;
        match entry {
            Entry::Live => {}
            Entry::Asking(allowed) => {
                let asks = HostEvent::Asks {
                    question,
                    key,
                    name: hello.name.clone(),
                    device: hello.device,
                    digits,
                };
                self.tell(asks, HostEvent::AskEnded { question });
                let is_let_in = select_biased! {
                    allowed = allowed.recv_async().fuse() => allowed.is_ok(),
                    () = speaking => return None,
                    _ = hearing.next_short().fuse() => return None,
                    _ = async_io::Timer::after(QUESTION_LIMIT).fuse() => {
                        !self.hosting.room.turn_away(question)
                    }
                };
                if !is_let_in {
                    return close(speaking, hearing).await;
                }
            }
            Entry::Outdated(sentence) => {
                (self.hosting.tell)(HostEvent::Outdated { sentence });
                return close(speaking, hearing).await;
            }
        }
        let link = self.number;
        let entered = HostEvent::Entered {
            link,
            key,
            name: hello.name,
            device: hello.device,
        };
        self.tell(entered, HostEvent::Left { link });
        select(speaking, pin!(self.listen(hearing))).await;
        Some(())
    }

    async fn shake_hands(&self, stream: Wire) -> Option<(Socket, Proven)> {
        let Hosting {
            ourselves, room, ..
        } = &*self.hosting;
        let mut socket = Socket::accept(stream).await?;
        let first = socket.next().await?;
        let (answer, is_used) = room.answer(self.number, &ourselves.key, &first)?;
        self.is_invitation_used.set(is_used);
        match answer {
            Answer::Unpaired { reply } => {
                socket.send(reply).await?;
                None
            }
            Answer::Unproven { reply, unproven } => {
                socket.send(reply).await?;
                let hello = socket.next().await?;
                let proven = room.prove(self.number, *unproven, &hello)?;
                Some((socket, proven))
            }
        }
    }

    async fn listen(&self, mut hearing: Hearing) {
        while let Some(message) = hearing.next().await {
            match wire::read(&message) {
                Ok(message) => (self.hosting.tell)(HostEvent::Said {
                    link: self.number,
                    message,
                }),
                Err(unreadable) => eprintln!("remote client: {unreadable}"),
            }
        }
    }
}

async fn close(speaking: impl Future<Output = ()>, mut hearing: Hearing) -> Option<()> {
    let said_and_heard = async {
        speaking.await;
        hearing.end().await;
    };
    within(CLOSE_LIMIT, said_and_heard).await
}
