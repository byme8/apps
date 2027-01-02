use std::fmt;
use std::net::Ipv6Addr;
use std::str::FromStr;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use zeroize::Zeroizing;

use super::key::{PublicKey, Secret};

const START: &str = "harness://pair?";
const MAX_TEXT: usize = 2048;
const MAX_ADDRESSES: usize = 16;
const MAX_HOST: usize = 253;
const MAX_ZONE: usize = 32;
const KEPT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'.')
    .remove(b'-')
    .remove(b'_')
    .remove(b':');

pub const MAX_OWN_ADDRESSES: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLink;

impl fmt::Display for BadLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("This is not a pairing link of Harness.")
    }
}

impl std::error::Error for BadLink {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    host: String,
    port: u16,
}

fn is_word(text: &str) -> bool {
    let is_kept = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_');
    !text.is_empty() && text.chars().all(is_kept)
}

fn is_ipv6(host: &str) -> bool {
    let (address, zone) = match host.split_once('%') {
        Some((address, zone)) => (address, Some(zone)),
        None => (host, None),
    };
    address.parse::<Ipv6Addr>().is_ok()
        && zone.is_none_or(|zone| zone.len() <= MAX_ZONE && is_word(zone))
}

impl Address {
    pub fn new(host: &str, port: u16) -> Result<Self, BadLink> {
        let is_name = host.len() <= MAX_HOST && is_word(host);
        if port == 0 || !(is_name || is_ipv6(host)) {
            return Err(BadLink);
        }
        Ok(Self {
            host: host.to_string(),
            port,
        })
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

impl FromStr for Address {
    type Err = BadLink;

    fn from_str(text: &str) -> Result<Self, BadLink> {
        let (host, port) = text.rsplit_once(':').ok_or(BadLink)?;
        let port = port.parse().map_err(|_| BadLink)?;
        let bare = host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'));
        match bare {
            Some(host) if is_ipv6(host) => Self::new(host, port),
            None if is_word(host) => Self::new(host, port),
            _ => Err(BadLink),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Invitation {
    pub(super) host: PublicKey,
    pub(super) secret: Secret,
    pub(super) addresses: Vec<Address>,
}

fn put<T>(place: &mut Option<T>, value: T) -> Result<(), BadLink> {
    match place.replace(value) {
        Some(_) => Err(BadLink),
        None => Ok(()),
    }
}

impl Invitation {
    pub fn host(&self) -> PublicKey {
        self.host
    }

    pub fn addresses(&self) -> &[Address] {
        &self.addresses
    }

    pub fn to_link(&self) -> Zeroizing<String> {
        let secret = self.secret.to_text();
        let mut link = Zeroizing::new(String::with_capacity(MAX_TEXT));
        link.push_str(START);
        link.push_str("key=");
        link.push_str(&self.host.to_string());
        link.push_str("&secret=");
        link.push_str(&secret);
        for address in &self.addresses {
            link.push_str("&at=");
            link.extend(utf8_percent_encode(&address.to_string(), KEPT));
        }
        link
    }
}

impl FromStr for Invitation {
    type Err = BadLink;

    fn from_str(text: &str) -> Result<Self, BadLink> {
        let text = text.trim();
        if text.len() > MAX_TEXT {
            return Err(BadLink);
        }
        let parameters = text.strip_prefix(START).ok_or(BadLink)?;
        let (mut host, mut secret, mut addresses) = (None, None, Vec::new());
        for parameter in parameters.split('&') {
            let Some((name, value)) = parameter.split_once('=') else {
                continue;
            };
            match name {
                "key" => put(&mut host, value.parse().map_err(|_| BadLink)?)?,
                "secret" => put(&mut secret, Secret::read(value).ok_or(BadLink)?)?,
                "at" => {
                    let value = percent_decode_str(value).decode_utf8();
                    addresses.push(value.map_err(|_| BadLink)?.parse()?);
                }
                _ => {}
            }
        }
        if addresses.len() > MAX_ADDRESSES {
            return Err(BadLink);
        }
        Ok(Self {
            host: host.ok_or(BadLink)?,
            secret: secret.ok_or(BadLink)?,
            addresses,
        })
    }
}
