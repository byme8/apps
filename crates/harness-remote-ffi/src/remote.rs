use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use harness_remote::link::{Client, ClientEvent, End, Ourselves, Target};
use harness_remote::seal::{Address, BadLink, DeviceKey, Invitation, PublicKey};
use harness_remote::wire::{DeviceKind, DeviceName, FromClient, FromHost, List};
use zeroize::Zeroizing;

use crate::acts::{PresentRun, SendEnd};
use crate::error::RemoteError;
use crate::talk::{OpenThread, Reading, TalkNews, Told};
use crate::threads::{Listed, ThreadSection};

#[derive(Clone, Debug, uniffi::Record)]
pub struct Mac {
    pub key: String,
    pub name: String,
    pub addresses: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RemoteEnd {
    Unpaired,
    LinkRefused,
    NotLetIn,
    Unreachable,
    Broken,
    Outdated,
}

#[derive(Clone, Debug, uniffi::Enum)]
pub enum RemoteEvent {
    Connecting,
    Waiting { digits: String },
    Live { mac: Mac, run: String },
    Threads { sections: Vec<ThreadSection> },
    Talk { news: TalkNews },
    NotOpen { thread: u64, why: String },
    Done { id: String, end: SendEnd },
    Offline,
    Ended { end: RemoteEnd, text: String },
}

#[uniffi::export(with_foreign)]
pub trait RemoteEvents: Send + Sync {
    fn happened(&self, event: RemoteEvent);
}

#[derive(uniffi::Object)]
pub struct RemoteLink {
    pub(crate) client: Arc<Client>,
    pub(crate) run: Arc<PresentRun>,
    reading: Arc<Reading>,
}

struct Teller {
    host: PublicKey,
    addresses: Mutex<Vec<Address>>,
    threads: Mutex<Listed>,
    reading: Arc<Reading>,
    run: Arc<PresentRun>,
    events: Arc<dyn RemoteEvents>,
}

impl Teller {
    fn worked(&self, address: Address) -> Vec<String> {
        let mut addresses = self
            .addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        addresses.retain(|other| *other != address);
        addresses.insert(0, address);
        addresses.iter().map(ToString::to_string).collect()
    }

    fn listed(&self, list: List) -> Vec<ThreadSection> {
        let mut threads = self.threads.lock().unwrap_or_else(PoisonError::into_inner);
        threads.hear(list, now());
        threads.sections()
    }

    fn tell(&self, event: ClientEvent) {
        match &event {
            ClientEvent::Live { welcome, .. } => self.run.turn_to(Some(welcome.run.clone())),
            ClientEvent::Said(_) => {}
            _ => self.run.turn_to(None),
        }
        let event = match event {
            ClientEvent::Connecting => RemoteEvent::Connecting,
            ClientEvent::Waiting { digits } => RemoteEvent::Waiting {
                digits: digits.to_string().replace(' ', ""),
            },
            ClientEvent::Live { welcome, address } => RemoteEvent::Live {
                mac: Mac {
                    key: self.host.to_string(),
                    name: welcome.name.as_str().to_owned(),
                    addresses: self.worked(address),
                },
                run: welcome.run.as_str().to_owned(),
            },
            ClientEvent::Said(FromHost::List(list)) => RemoteEvent::Threads {
                sections: self.listed(list),
            },
            ClientEvent::Said(FromHost::Done { id, result }) => RemoteEvent::Done {
                id: id.as_str().to_owned(),
                end: result.into(),
            },
            ClientEvent::Said(message) => match self.reading.hear(message) {
                Some(Told::News(news)) => RemoteEvent::Talk { news },
                Some(Told::NotOpen { thread, why }) => RemoteEvent::NotOpen { thread, why },
                None => return,
            },
            ClientEvent::Offline => RemoteEvent::Offline,
            ClientEvent::Ended(end) => RemoteEvent::Ended {
                text: end.to_string(),
                end: kind(&end),
            },
        };
        self.events.happened(event);
    }
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

fn kind(end: &End) -> RemoteEnd {
    match end {
        End::Unpaired => RemoteEnd::Unpaired,
        End::LinkRefused => RemoteEnd::LinkRefused,
        End::NotLetIn => RemoteEnd::NotLetIn,
        End::Unreachable => RemoteEnd::Unreachable,
        End::Broken => RemoteEnd::Broken,
        End::Outdated(_) => RemoteEnd::Outdated,
    }
}

fn start(
    key: Vec<u8>,
    name: String,
    target: Target,
    events: Arc<dyn RemoteEvents>,
) -> Result<RemoteLink, RemoteError> {
    let key = Zeroizing::new(key);
    let private = key.as_slice().try_into().map_err(|_| RemoteError::BadKey)?;
    let ourselves = Ourselves {
        key: DeviceKey::from_private(private),
        name: DeviceName::from(name),
        device: DeviceKind::Android,
    };
    let (host, addresses) = match &target {
        Target::Pair(invitation) => (invitation.host(), invitation.addresses().to_vec()),
        Target::Known { host, addresses } => (*host, addresses.clone()),
    };
    let reading = Arc::new(Reading::default());
    let run = Arc::new(PresentRun::default());
    let teller = Teller {
        host,
        addresses: Mutex::new(addresses),
        threads: Mutex::default(),
        reading: reading.clone(),
        run: run.clone(),
        events,
    };
    let client = Client::start(ourselves, target, move |event| teller.tell(event))
        .map_err(|e| RemoteError::NotStarted(e.to_string()))?;
    let client = Arc::new(client);
    reading.speaks_through(&client);
    Ok(RemoteLink {
        client,
        run,
        reading,
    })
}

fn invitation(link: String) -> Result<Invitation, RemoteError> {
    let link = Zeroizing::new(link);
    link.trim()
        .parse()
        .map_err(|e: BadLink| RemoteError::BadLink(e.to_string()))
}

#[uniffi::export]
pub fn new_key() -> Vec<u8> {
    DeviceKey::generate().private_to_store().to_vec()
}

#[uniffi::export]
impl RemoteLink {
    #[uniffi::constructor]
    pub fn pair(
        key: Vec<u8>,
        name: String,
        link: String,
        events: Arc<dyn RemoteEvents>,
    ) -> Result<Self, RemoteError> {
        start(key, name, Target::Pair(invitation(link)?), events)
    }

    #[uniffi::constructor]
    pub fn known(
        key: Vec<u8>,
        name: String,
        mac: Mac,
        events: Arc<dyn RemoteEvents>,
    ) -> Result<Self, RemoteError> {
        let host = mac.key.parse().map_err(|_| RemoteError::BadMac)?;
        let addresses = mac.addresses.iter().map(|text| text.parse());
        let addresses = addresses
            .collect::<Result<_, _>>()
            .map_err(|_: BadLink| RemoteError::BadMac)?;
        start(key, name, Target::Known { host, addresses }, events)
    }

    pub fn watch_list(&self) -> bool {
        self.client.send(&FromClient::WatchList {})
    }

    pub fn open(&self, thread: Arc<OpenThread>) -> bool {
        self.reading.open(thread)
    }

    pub fn leave(&self) -> bool {
        self.reading.leave()
    }

    pub fn older(&self) {
        self.reading.older();
    }

    pub fn looking(&self, is_looking: bool) -> bool {
        self.reading.look(is_looking)
    }

    pub fn try_now(&self) {
        self.client.try_now();
    }
}
