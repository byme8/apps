use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::time::Instant;

use sysinfo::Networks;

use super::machine::{AdapterInfo, AdapterReading};

pub struct Adapters {
    networks: Networks,
    at: Option<Instant>,
    info: HashMap<String, Arc<AdapterInfo>>,
}

impl Default for Adapters {
    fn default() -> Self {
        Self {
            networks: Networks::new_with_refreshed_list(),
            at: None,
            info: HashMap::new(),
        }
    }
}

fn luid_of(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn is_link_local(ip: Ipv6Addr) -> bool {
    (ip.segments()[0] & 0xffc0) == 0xfe80
}

impl Adapters {
    pub fn read(&mut self) -> Vec<AdapterReading> {
        let now = Instant::now();
        let seconds = self.at.map(|at| (now - at).as_secs_f64());
        self.at = Some(now);
        self.networks.refresh(true);

        let mut out = Vec::new();
        for (name, data) in self.networks.list() {
            if name.starts_with("lo") || data.ip_networks().is_empty() {
                continue;
            }
            let info = self
                .info
                .entry(name.clone())
                .or_insert_with(|| {
                    let (mut ipv4, mut ipv6, mut link_local) = (None, None, None);
                    for net in data.ip_networks() {
                        match net.addr {
                            IpAddr::V4(v4) if ipv4.is_none() => ipv4 = Some(v4.to_string()),
                            IpAddr::V6(v6) => {
                                if is_link_local(v6) {
                                    link_local.get_or_insert(v6.to_string());
                                } else {
                                    ipv6.get_or_insert(v6.to_string());
                                }
                            }
                            _ => {}
                        }
                    }
                    let connection = if name.starts_with("en") {
                        "Ethernet / Wi-Fi"
                    } else if name.starts_with("utun") {
                        "VPN"
                    } else {
                        "Other"
                    };
                    Arc::new(AdapterInfo {
                        description: name.clone(),
                        connection: connection.to_owned(),
                        ipv4,
                        ipv6: ipv6.or(link_local),
                    })
                })
                .clone();

            let (send, receive) = match seconds {
                Some(s) if s > 0.0 => (data.transmitted() as f64 / s, data.received() as f64 / s),
                _ => (0.0, 0.0),
            };
            out.push(AdapterReading {
                luid: luid_of(name),
                name: name.clone(),
                send,
                receive,
                info,
            });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }
}
