use std::fmt;

use crate::seal::{Address, Digits, PublicKey};
use crate::wire::{DeviceKind, DeviceName, FromClient, FromHost, Welcome};

#[derive(Clone, Debug)]
pub enum HostEvent {
    InvitationUsed,
    Asks {
        question: u64,
        key: PublicKey,
        name: DeviceName,
        device: DeviceKind,
        digits: Digits,
    },
    AskEnded {
        question: u64,
    },
    Entered {
        link: u64,
        key: PublicKey,
        name: DeviceName,
        device: DeviceKind,
    },
    Said {
        link: u64,
        message: FromClient,
    },
    Left {
        link: u64,
    },
    Outdated {
        sentence: String,
    },
}

#[derive(Clone, Debug)]
pub enum ClientEvent {
    Connecting,
    Waiting { digits: Digits },
    Live { welcome: Welcome, address: Address },
    Said(FromHost),
    Offline,
    Ended(End),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Unpaired,
    LinkRefused,
    NotLetIn,
    Unreachable,
    Broken,
    Outdated(String),
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unpaired => "This device is no longer paired.",
            Self::LinkRefused => "This pairing link does not work. Make a new one.",
            Self::NotLetIn => "This device was not let in.",
            Self::Unreachable => "The other device cannot be reached.",
            Self::Broken => "The connection broke while pairing. Try again.",
            Self::Outdated(sentence) => sentence,
        })
    }
}
