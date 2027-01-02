use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;
use std::net::IpAddr;

use flume::Sender;

use super::near::network_of;
use super::outbox::Outbox;
use crate::seal::PublicKey;

const MAX_UNPROVEN: usize = 32;

pub enum Stage {
    Unproven,
    Asking {
        key: PublicKey,
        outbox: Outbox,
        allowed: Sender<()>,
    },
    Closing,
    Live {
        key: PublicKey,
        outbox: Outbox,
    },
}

pub struct Connection {
    from: IpAddr,
    pub stage: Stage,
    _stop: Sender<Infallible>,
}

impl Connection {
    pub fn new(from: IpAddr, stop: Sender<Infallible>) -> Self {
        Self {
            from: network_of(from),
            stage: Stage::Unproven,
            _stop: stop,
        }
    }

    fn is_unproven(&self) -> bool {
        matches!(self.stage, Stage::Unproven)
    }

    fn is_of(&self, device: &PublicKey) -> bool {
        match &self.stage {
            Stage::Asking { key, .. } | Stage::Live { key, .. } => key == device,
            Stage::Unproven | Stage::Closing => false,
        }
    }
}

#[derive(Default)]
pub struct Connections(BTreeMap<u64, Connection>);

impl Connections {
    pub fn admit(&mut self, number: u64, connection: Connection) {
        self.make_space();
        self.0.insert(number, connection);
    }

    fn make_space(&mut self) {
        let mut each: HashMap<IpAddr, usize> = HashMap::new();
        for connection in self.0.values().filter(|one| one.is_unproven()) {
            *each.entry(connection.from).or_default() += 1;
        }
        if each.values().sum::<usize>() < MAX_UNPROVEN {
            return;
        }
        let most = each.values().max();
        let oldest = self
            .0
            .iter()
            .find(|(_, one)| one.is_unproven() && each.get(&one.from) == most);
        if let Some(number) = oldest.map(|(number, _)| *number) {
            self.0.remove(&number);
        }
    }

    pub fn get(&mut self, number: u64) -> Option<&mut Connection> {
        self.0.get_mut(&number)
    }

    pub fn take_place(&mut self, number: u64, key: &PublicKey, stage: Stage) {
        self.0
            .retain(|other, connection| *other == number || !connection.is_of(key));
        if let Some(connection) = self.0.get_mut(&number) {
            connection.stage = stage;
        }
    }

    pub fn end(&mut self, number: u64) {
        self.0.remove(&number);
    }

    pub fn end_all_of(&mut self, key: &PublicKey) {
        self.0.retain(|_, connection| !connection.is_of(key));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}
