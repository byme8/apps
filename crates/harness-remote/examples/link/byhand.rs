use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use async_tungstenite::tungstenite::{Message, WebSocket, accept, client};
use harness_remote::link::Ourselves;
use harness_remote::seal::{
    Address, Answer, Call, Invitation, Invitations, Moment, PublicKey, Session, answer,
};
use harness_remote::wire::{
    self, DeviceKind, DeviceName, FromClient, FromHost, Hello, Id, Versions, Welcome,
};

use super::Shown;

pub struct ByHand {
    socket: WebSocket<TcpStream>,
    session: Session,
}

const TOO_NEW: Versions = Versions {
    oldest: 2,
    newest: 3,
};

impl ByHand {
    pub fn call(port: u16, call: Call) -> Shown<Self> {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        let (mut socket, _) = client("ws://harness/", stream)?;
        socket.send(Message::binary(call.first_frame().to_vec()))?;
        let reply = socket.read()?.into_data();
        let session = call.finish(&reply)?;
        Ok(Self { socket, session })
    }

    pub fn hello(&mut self, is_too_new: bool) -> Shown {
        let hello = FromClient::Hello(Hello {
            versions: if is_too_new { TOO_NEW } else { Versions::OURS },
            name: DeviceName::from("Hand".to_string()),
            device: DeviceKind::Android,
        });
        for frame in self.session.seal(&wire::write(&hello)?)? {
            self.socket.send(Message::binary(frame))?;
        }
        Ok(())
    }

    pub fn start_of_a_large_message(&mut self) -> Shown {
        let frames = self.session.seal(&vec![b'x'; 1_000_000])?;
        self.socket.send(Message::binary(frames[0].clone()))?;
        Ok(())
    }

    pub fn hears(&mut self) -> String {
        loop {
            let Ok(Message::Binary(frame)) = self.socket.read() else {
                return "nothing, closed".into();
            };
            match self.session.open(&frame) {
                Ok(Some(message)) if message.is_empty() => {}
                Ok(Some(message)) => return format!("{:?}", wire::read::<FromHost>(&message)),
                _ => return "something broken".into(),
            }
        }
    }
}

pub fn too_new_host(ourselves: Ourselves) -> Shown<Invitation> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let at = Address::new("127.0.0.1", listener.local_addr()?.port())?;
    let mut invitations = Invitations::default();
    let invitation = invitations.open(&ourselves.key, vec![at], Moment::now())?;
    thread::spawn(move || -> Option<()> {
        let mut socket = accept(listener.accept().ok()?.0).ok()?;
        let first = socket.read().ok()?.into_data();
        let nobody = |_: &PublicKey| false;
        let answer = answer(
            &ourselves.key,
            &first,
            &mut invitations,
            Moment::now(),
            nobody,
        );
        let Answer::Unproven { reply, unproven } = answer.ok()? else {
            return None;
        };
        socket.send(Message::binary(reply)).ok()?;
        let hello = socket.read().ok()?.into_data();
        let (mut session, _, _) = unproven.prove(&hello, &invitations, |_| true).ok()?;
        let welcome = FromHost::Welcome(Welcome {
            versions: TOO_NEW,
            run: Id::random(),
            name: ourselves.name,
            device: ourselves.device,
        });
        for frame in session.seal(&wire::write(&welcome).ok()?).ok()? {
            socket.send(Message::binary(frame)).ok()?;
        }
        socket.read().ok().map(|_| ())
    });
    Ok(invitation)
}
