mod client;
mod connections;
mod events;
mod guest;
mod host;
mod line;
mod near;
mod outbox;
mod paced;
mod reach;
mod room;
mod socket;

use std::pin::pin;
use std::time::Duration;

use async_io::Timer;
use futures::future::{Either, select};

use crate::seal::DeviceKey;
use crate::wire::{DeviceKind, DeviceName};

pub use client::{Client, Target};
pub use events::{ClientEvent, End, HostEvent};
pub use host::Host;

pub const HANDSHAKE_LIMIT: Duration = Duration::from_secs(5);
pub const QUESTION_LIMIT: Duration = Duration::from_secs(60);

#[derive(Clone, Debug)]
pub struct Ourselves {
    pub key: DeviceKey,
    pub name: DeviceName,
    pub device: DeviceKind,
}

async fn within<T>(limit: Duration, work: impl Future<Output = T>) -> Option<T> {
    match select(pin!(work), Timer::after(limit)).await {
        Either::Left((done, _)) => Some(done),
        Either::Right(_) => None,
    }
}
