use std::time::Duration;

use super::key::{DeviceKey, Secret};
use super::link_text::{Address, BadLink, Invitation, MAX_OWN_ADDRESSES};
use super::moment::Moment;

pub const INVITATION_LIFE: Duration = Duration::from_secs(10 * 60);
const MAX_LINK: usize = 1536;

struct Open {
    secret: Secret,
    since: Moment,
}

#[derive(Default)]
pub struct Invitations {
    open: Option<Open>,
    number: u64,
}

impl Invitations {
    pub fn open(
        &mut self,
        host: &DeviceKey,
        addresses: Vec<Address>,
        now: Moment,
    ) -> Result<Invitation, BadLink> {
        let invitation = Invitation {
            host: host.public(),
            secret: Secret::generate(),
            addresses,
        };
        if invitation.addresses.len() > MAX_OWN_ADDRESSES || invitation.to_link().len() > MAX_LINK {
            return Err(BadLink);
        }
        self.withdraw();
        self.open = Some(Open {
            secret: invitation.secret.clone(),
            since: now,
        });
        Ok(invitation)
    }

    pub fn withdraw(&mut self) {
        self.open = None;
        self.number += 1;
    }

    pub fn is_open(&self, now: Moment) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| now.is_within(INVITATION_LIFE, &open.since))
    }

    pub(super) fn secret_or_random(&self, now: Moment) -> Secret {
        let random = Secret::generate();
        match &self.open {
            Some(open) if self.is_open(now) => open.secret.clone(),
            _ => random,
        }
    }

    pub(super) fn spend(&mut self) -> u64 {
        self.open = None;
        self.number
    }

    pub(super) fn is_standing(&self, number: u64) -> bool {
        self.number == number
    }
}
