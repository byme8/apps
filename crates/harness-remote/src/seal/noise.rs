use snow::{Builder, HandshakeState};

use super::Refused;
use super::key::{DeviceKey, PublicKey, Secret};

const KNOWN: &str = "Noise_IK_25519_ChaChaPoly_BLAKE2s";
const PAIR: &str = "Noise_IKpsk1_25519_ChaChaPoly_BLAKE2s";
const SECRET_PLACE: u8 = 1;

pub const FIRST_LENGTH: usize = 129;
pub const REPLY_LENGTH: usize = 49;
pub const GO_ON: u8 = 1;
pub const UNPAIRED: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Pair = 1,
    Known = 2,
}

impl Way {
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Pair),
            2 => Some(Self::Known),
            _ => None,
        }
    }

    fn prologue(self) -> &'static [u8] {
        match self {
            Self::Pair => b"harness-remote 1 pair",
            Self::Known => b"harness-remote 1 known",
        }
    }
}

pub fn handshake(
    own: &DeviceKey,
    secret: Option<&Secret>,
    host: Option<&PublicKey>,
) -> Result<HandshakeState, Refused> {
    let (way, name) = match secret {
        Some(_) => (Way::Pair, PAIR),
        None => (Way::Known, KNOWN),
    };
    let build = || {
        let builder = Builder::new(name.parse()?)
            .prologue(way.prologue())?
            .local_private_key(&**own.private_to_store())?;
        let builder = match secret {
            Some(secret) => builder.psk(SECRET_PLACE, secret.as_bytes())?,
            None => builder,
        };
        match host {
            Some(host) => builder
                .remote_public_key(host.as_bytes())?
                .build_initiator(),
            None => builder.build_responder(),
        }
    };
    build().map_err(|_: snow::Error| Refused)
}
