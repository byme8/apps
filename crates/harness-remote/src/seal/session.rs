use std::fmt;

use snow::{HandshakeState, TransportState};

use super::Refused;
use super::digits::{Digits, Share};

const TAG: usize = 16;
const HEAD: usize = 4;
const MAX_PART: usize = MAX_FRAME - TAG;

pub const MAX_FRAME: usize = 65_535;
pub const MAX_MESSAGE: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SealError {
    TooLarge,
    Broken,
}

impl fmt::Display for SealError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "the message is too large",
            Self::Broken => "the link is broken",
        })
    }
}

impl std::error::Error for SealError {}

struct Arriving {
    length: usize,
    message: Vec<u8>,
}

pub(super) struct Channel {
    transport: Option<TransportState>,
    arriving: Option<Arriving>,
}

pub struct Session {
    channel: Channel,
    digits: Digits,
    share_to_send: Option<Share>,
}

impl Session {
    pub(super) fn proven(channel: Channel, digits: Digits) -> Self {
        Self {
            channel,
            digits,
            share_to_send: None,
        }
    }

    pub(super) fn to_prove(noise: HandshakeState, share: Share) -> Result<Self, Refused> {
        let digits = Digits::of(noise.get_handshake_hash(), &share);
        Ok(Self {
            channel: Channel::after(noise)?,
            digits,
            share_to_send: Some(share),
        })
    }

    pub fn digits(&self) -> Digits {
        self.digits
    }

    pub fn is_broken(&self) -> bool {
        self.channel.transport.is_none()
    }

    pub fn seal(&mut self, message: &[u8]) -> Result<Vec<Vec<u8>>, SealError> {
        let Some(share) = &self.share_to_send else {
            return self.channel.seal(message);
        };
        let frames = self.channel.seal(&[share.as_bytes(), message].concat())?;
        self.share_to_send = None;
        Ok(frames)
    }

    pub fn open(&mut self, frame: &[u8]) -> Result<Option<Vec<u8>>, SealError> {
        self.channel.open(frame)
    }
}

impl Channel {
    pub fn after(noise: HandshakeState) -> Result<Self, Refused> {
        let transport = noise.into_transport_mode().map_err(|_| Refused)?;
        Ok(Self {
            transport: Some(transport),
            arriving: None,
        })
    }

    fn end(&mut self) {
        self.transport = None;
        self.arriving = None;
    }

    pub fn seal(&mut self, message: &[u8]) -> Result<Vec<Vec<u8>>, SealError> {
        if message.len() > MAX_MESSAGE {
            return Err(SealError::TooLarge);
        }
        let length = u32::try_from(message.len()).map_err(|_| SealError::TooLarge)?;
        let (start, rest) = message.split_at(message.len().min(MAX_PART - HEAD));
        let first = [&length.to_be_bytes(), start].concat();
        let parts = std::iter::once(&*first).chain(rest.chunks(MAX_PART));
        let frames = parts.map(|part| self.seal_part(part)).collect();
        if frames == Err(SealError::Broken) {
            self.end();
        }
        frames
    }

    fn seal_part(&mut self, part: &[u8]) -> Result<Vec<u8>, SealError> {
        let transport = self.transport.as_mut().ok_or(SealError::Broken)?;
        let mut frame = vec![0; part.len() + TAG];
        let length = transport
            .write_message(part, &mut frame)
            .map_err(|_| SealError::Broken)?;
        frame.truncate(length);
        Ok(frame)
    }

    pub fn open(&mut self, frame: &[u8]) -> Result<Option<Vec<u8>>, SealError> {
        let opened = self.open_part(frame);
        if opened.is_err() {
            self.end();
        }
        opened
    }

    fn open_part(&mut self, frame: &[u8]) -> Result<Option<Vec<u8>>, SealError> {
        let transport = self.transport.as_mut().ok_or(SealError::Broken)?;
        if frame.len() > MAX_FRAME {
            return Err(SealError::Broken);
        }
        let mut part = vec![0; frame.len()];
        let length = transport
            .read_message(frame, &mut part)
            .map_err(|_| SealError::Broken)?;
        part.truncate(length);
        let arriving = match self.arriving.take() {
            Some(_) if part.is_empty() => return Err(SealError::Broken),
            Some(mut arriving) => {
                if part.len() > arriving.length - arriving.message.len() {
                    return Err(SealError::Broken);
                }
                arriving.message.extend_from_slice(&part);
                arriving
            }
            None => Arriving::start(&part)?,
        };
        if arriving.message.len() == arriving.length {
            return Ok(Some(arriving.message));
        }
        self.arriving = Some(arriving);
        Ok(None)
    }
}

impl Arriving {
    fn start(part: &[u8]) -> Result<Self, SealError> {
        let (head, text) = part.split_first_chunk::<HEAD>().ok_or(SealError::Broken)?;
        let length = u32::from_be_bytes(*head) as usize;
        if length > MAX_MESSAGE {
            return Err(SealError::TooLarge);
        }
        if text.len() > length {
            return Err(SealError::Broken);
        }
        Ok(Self {
            length,
            message: text.to_vec(),
        })
    }
}
