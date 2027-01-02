use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use snow::params::DHChoice;
use snow::resolvers::{CryptoResolver, DefaultResolver};
use snow::types::Dh;
use zeroize::Zeroizing;

use super::Refused;

pub const KEY_LENGTH: usize = 32;

fn curve() -> Box<dyn Dh> {
    DefaultResolver
        .resolve_dh(&DHChoice::Curve25519)
        .expect("snow is built with Curve25519")
}

fn random() -> Zeroizing<[u8; KEY_LENGTH]> {
    let mut bytes = Zeroizing::new([0; KEY_LENGTH]);
    getrandom::fill(&mut *bytes).expect("the system gives random bytes");
    bytes
}

fn read(text: &str) -> Option<Zeroizing<[u8; KEY_LENGTH]>> {
    let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(text).ok()?);
    let mut read = Zeroizing::new([0; KEY_LENGTH]);
    if bytes.len() != KEY_LENGTH {
        return None;
    }
    read.copy_from_slice(&bytes);
    Some(read)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PublicKey([u8; KEY_LENGTH]);

impl PublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Refused> {
        let bytes: [u8; KEY_LENGTH] = bytes.try_into().map_err(|_| Refused)?;
        let mut probe = curve();
        probe.set(&[1; KEY_LENGTH]);
        let mut shared = [0; KEY_LENGTH];
        probe.dh(&bytes, &mut shared).map_err(|_| Refused)?;
        if shared == [0; KEY_LENGTH] {
            return Err(Refused);
        }
        Ok(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LENGTH] {
        &self.0
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&URL_SAFE_NO_PAD.encode(self.0))
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PublicKey({self})")
    }
}

impl FromStr for PublicKey {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Refused> {
        Self::from_bytes(&*read(text).ok_or(Refused)?)
    }
}

#[derive(Clone)]
pub struct DeviceKey {
    private: Zeroizing<[u8; KEY_LENGTH]>,
    public: PublicKey,
}

impl DeviceKey {
    pub fn generate() -> Self {
        Self::of(random())
    }

    pub fn from_private(private: &[u8; KEY_LENGTH]) -> Self {
        Self::of(Zeroizing::new(*private))
    }

    fn of(private: Zeroizing<[u8; KEY_LENGTH]>) -> Self {
        let mut pair = curve();
        pair.set(&*private);
        let mut public = [0; KEY_LENGTH];
        public.copy_from_slice(pair.pubkey());
        Self {
            private,
            public: PublicKey(public),
        }
    }

    pub fn public(&self) -> PublicKey {
        self.public
    }

    pub fn private_to_store(&self) -> &Zeroizing<[u8; KEY_LENGTH]> {
        &self.private
    }
}

impl fmt::Debug for DeviceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DeviceKey({}, private part hidden)", self.public)
    }
}

#[derive(Clone)]
pub struct Secret(Zeroizing<[u8; KEY_LENGTH]>);

impl Secret {
    pub(super) fn generate() -> Self {
        Self(random())
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        read(text).map(Self)
    }

    pub(super) fn to_text(&self) -> Zeroizing<String> {
        Zeroizing::new(URL_SAFE_NO_PAD.encode(*self.0))
    }

    pub(super) fn as_bytes(&self) -> &[u8; KEY_LENGTH] {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(hidden)")
    }
}
