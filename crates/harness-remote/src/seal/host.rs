use super::Refused;
use super::digits::{Digits, Promise, Share};
use super::invitations::Invitations;
use super::key::{DeviceKey, PublicKey};
use super::moment::Moment;
use super::noise::{FIRST_LENGTH, GO_ON, REPLY_LENGTH, UNPAIRED, Way, handshake};
use super::session::{Channel, Session};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caller {
    pub key: PublicKey,
    pub is_new: bool,
}

pub enum Answer {
    Unproven {
        reply: Vec<u8>,
        unproven: Box<Unproven>,
    },
    Unpaired {
        reply: Vec<u8>,
    },
}

pub struct Unproven {
    channel: Channel,
    handshake: Vec<u8>,
    promise: Promise,
    key: PublicKey,
    invitation: Option<u64>,
}

pub fn answer(
    own: &DeviceKey,
    first: &[u8],
    invitations: &mut Invitations,
    now: Moment,
    is_paired: impl FnOnce(&PublicKey) -> bool,
) -> Result<Answer, Refused> {
    if first.len() != FIRST_LENGTH {
        return Err(Refused);
    }
    let way = Way::of(first[0]).ok_or(Refused)?;
    let secret = (way == Way::Pair).then(|| invitations.secret_or_random(now));
    let mut noise = handshake(own, secret.as_ref(), None)?;
    let mut promised = [0; FIRST_LENGTH];
    let length = noise
        .read_message(&first[1..], &mut promised)
        .map_err(|_| Refused)?;
    let invitation = (way == Way::Pair).then(|| invitations.spend());
    let promise = Promise::read(&promised[..length]).ok_or(Refused)?;
    let key = PublicKey::from_bytes(noise.get_remote_static().ok_or(Refused)?)?;
    if key == own.public() {
        return Err(Refused);
    }
    let goes_on = invitation.is_some() || is_paired(&key);
    let word = if goes_on { GO_ON } else { UNPAIRED };
    let mut reply = vec![0; REPLY_LENGTH];
    let length = noise
        .write_message(&[word], &mut reply)
        .map_err(|_| Refused)?;
    reply.truncate(length);
    if !goes_on {
        return Ok(Answer::Unpaired { reply });
    }
    let unproven = Box::new(Unproven {
        handshake: noise.get_handshake_hash().to_vec(),
        channel: Channel::after(noise)?,
        promise,
        key,
        invitation,
    });
    Ok(Answer::Unproven { reply, unproven })
}

impl Unproven {
    pub fn prove(
        self,
        frame: &[u8],
        invitations: &Invitations,
        may_enter: impl FnOnce(&Caller) -> bool,
    ) -> Result<(Session, Caller, Vec<u8>), Refused> {
        let mut channel = self.channel;
        let opened = channel.open(frame).map_err(|_| Refused)?.ok_or(Refused)?;
        let (share, message) = Share::split_from(&opened).ok_or(Refused)?;
        if share.promise() != self.promise {
            return Err(Refused);
        }
        let caller = Caller {
            key: self.key,
            is_new: self.invitation.is_some(),
        };
        let is_standing = self
            .invitation
            .is_none_or(|number| invitations.is_standing(number));
        if !is_standing || !may_enter(&caller) {
            return Err(Refused);
        }
        let digits = Digits::of(&self.handshake, &share);
        let session = Session::proven(channel, digits);
        Ok((session, caller, message.to_vec()))
    }
}
