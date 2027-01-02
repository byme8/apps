use std::fmt;

use snow::params::HashChoice;
use snow::resolvers::{CryptoResolver, DefaultResolver};

const LABEL: &[u8] = b"harness-remote 1 digits";
const PROMISE: &[u8] = b"harness-remote 1 promise";
const HASH_LENGTH: usize = 32;
const USED: usize = 8;
const NUMBERS: u64 = 1_000_000;
const HALF: u64 = 1_000;

pub const SHARE_LENGTH: usize = 32;

fn hash_of(parts: [&[u8]; 3]) -> [u8; HASH_LENGTH] {
    let mut hash = DefaultResolver
        .resolve_hash(&HashChoice::Blake2s)
        .expect("snow is built with BLAKE2s");
    let mut out = [0; HASH_LENGTH];
    hash.reset();
    for part in parts {
        hash.input(part);
    }
    hash.result(&mut out);
    out
}

#[derive(Clone, Copy)]
pub struct Share([u8; SHARE_LENGTH]);

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Promise([u8; HASH_LENGTH]);

impl Share {
    pub fn generate() -> Self {
        let mut bytes = [0; SHARE_LENGTH];
        getrandom::fill(&mut bytes).expect("the system gives random bytes");
        Self(bytes)
    }

    pub fn split_from(message: &[u8]) -> Option<(Self, &[u8])> {
        let (share, rest) = message.split_first_chunk()?;
        Some((Self(*share), rest))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn promise(&self) -> Promise {
        Promise(hash_of([PROMISE, &self.0, &[]]))
    }
}

impl Promise {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digits(u64);

impl Digits {
    pub(super) fn of(handshake: &[u8], share: &Share) -> Self {
        let out = hash_of([LABEL, handshake, &share.0]);
        let mut used = [0; USED];
        used.copy_from_slice(&out[..USED]);
        Self(u64::from_le_bytes(used) % NUMBERS)
    }
}

impl fmt::Display for Digits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:03} {:03}", self.0 / HALF, self.0 % HALF)
    }
}
