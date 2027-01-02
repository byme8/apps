use std::fmt;

use snow::HandshakeState;

use super::Refused;
use super::digits::Share;
use super::key::{DeviceKey, PublicKey, Secret};
use super::link_text::Invitation;
use super::noise::{FIRST_LENGTH, GO_ON, REPLY_LENGTH, UNPAIRED, Way, handshake};
use super::session::Session;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotLinked {
    Unpaired,
    Refused,
}

impl fmt::Display for NotLinked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unpaired => "unpaired",
            Self::Refused => "refused",
        })
    }
}

impl std::error::Error for NotLinked {}

pub struct Call {
    noise: HandshakeState,
    first: Vec<u8>,
    share: Share,
}

impl Call {
    pub fn pair(own: &DeviceKey, invitation: &Invitation) -> Result<Self, Refused> {
        Self::start(own, &invitation.host, Some(&invitation.secret))
    }

    pub fn known(own: &DeviceKey, host: &PublicKey) -> Result<Self, Refused> {
        Self::start(own, host, None)
    }

    fn start(own: &DeviceKey, host: &PublicKey, secret: Option<&Secret>) -> Result<Self, Refused> {
        if *host == own.public() {
            return Err(Refused);
        }
        let way = match secret {
            Some(_) => Way::Pair,
            None => Way::Known,
        };
        let mut noise = handshake(own, secret, Some(host))?;
        let share = Share::generate();
        let mut first = vec![0; FIRST_LENGTH];
        first[0] = way as u8;
        let length = noise
            .write_message(share.promise().as_bytes(), &mut first[1..])
            .map_err(|_| Refused)?;
        first.truncate(length + 1);
        Ok(Self {
            noise,
            first,
            share,
        })
    }

    pub fn first_frame(&self) -> &[u8] {
        &self.first
    }

    pub fn finish(mut self, reply: &[u8]) -> Result<Session, NotLinked> {
        if reply.len() != REPLY_LENGTH {
            return Err(NotLinked::Refused);
        }
        let mut word = [0; REPLY_LENGTH];
        self.noise
            .read_message(reply, &mut word)
            .map_err(|_| NotLinked::Refused)?;
        match word[0] {
            GO_ON => Session::to_prove(self.noise, self.share).map_err(|_| NotLinked::Refused),
            UNPAIRED => Err(NotLinked::Unpaired),
            _ => Err(NotLinked::Refused),
        }
    }
}
