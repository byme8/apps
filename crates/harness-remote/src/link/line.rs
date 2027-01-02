use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use async_tungstenite::tungstenite::Message;

use super::outbox::Queue;
use super::socket::{Ears, Mouth, Socket, next_frame};
use super::within;
use crate::seal::Session;

const SIGN_OF_LIFE: Duration = Duration::from_secs(15);
const SILENCE_LIMIT: Duration = Duration::from_secs(40);
const WRITE_LIMIT: Duration = Duration::from_secs(30);

pub struct Speaking {
    mouth: Mouth,
    session: Rc<RefCell<Session>>,
    queue: Queue,
}

pub struct Hearing {
    ears: Ears,
    session: Rc<RefCell<Session>>,
}

pub fn line(socket: Socket, session: Session, queue: Queue) -> (Speaking, Hearing) {
    let (mouth, ears) = socket.split();
    let session = Rc::new(RefCell::new(session));
    let speaking = Speaking {
        mouth,
        session: session.clone(),
        queue,
    };
    (speaking, Hearing { ears, session })
}

impl Speaking {
    pub async fn run(mut self) {
        loop {
            let message = match within(SIGN_OF_LIFE, self.queue.next()).await {
                Some(Some(message)) => message,
                Some(None) => return,
                None => Vec::new(),
            };
            if self.say(&message).await.is_none() {
                return;
            }
            self.queue.sent(message.len());
        }
    }

    async fn say(&mut self, message: &[u8]) -> Option<()> {
        let frames = self.session.borrow_mut().seal(message).ok()?;
        for frame in frames {
            let sent = self.mouth.send(Message::binary(frame));
            within(WRITE_LIMIT, sent).await?.ok()?;
        }
        Some(())
    }
}

impl Hearing {
    async fn part(&mut self) -> Option<Option<Vec<u8>>> {
        let frame = within(SILENCE_LIMIT, next_frame(&mut self.ears)).await??;
        self.session.borrow_mut().open(&frame).ok()
    }

    pub async fn next(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.part().await? {
                Some(message) if !message.is_empty() => return Some(message),
                _ => {}
            }
        }
    }

    pub async fn next_short(&mut self) -> Option<Vec<u8>> {
        loop {
            let message = self.part().await??;
            if !message.is_empty() {
                return Some(message);
            }
        }
    }

    pub async fn end(&mut self) {
        while self.part().await.is_some() {}
    }
}
