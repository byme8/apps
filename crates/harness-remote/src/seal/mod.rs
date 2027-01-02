mod caller;
mod digits;
mod host;
mod invitations;
mod key;
mod link_text;
mod moment;
mod noise;
mod session;

use std::fmt;

pub use caller::{Call, NotLinked};
pub use digits::Digits;
pub use host::{Answer, Caller, Unproven, answer};
pub use invitations::{INVITATION_LIFE, Invitations};
pub use key::{DeviceKey, PublicKey, Secret};
pub use link_text::{Address, BadLink, Invitation, MAX_OWN_ADDRESSES};
pub use moment::Moment;
pub use session::{MAX_FRAME, MAX_MESSAGE, SealError, Session};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("refused")
    }
}

impl std::error::Error for Refused {}
