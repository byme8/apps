use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Instant;

use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST,
    GetAdaptersAddresses, GetIfTable2, IP_ADAPTER_ADDRESSES_LH, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6,
};

use super::machine::{AdapterInfo, AdapterReading};

const ETHERNET: u32 = 6;
const WIFI: u32 = 71;
const HARDWARE: u8 = 1;
const FILTER: u8 = 2;
const ADDRESS_ATTEMPTS: usize = 3;
const ADDRESS_BYTES: u32 = 16 * 1024;

#[derive(Default)]
pub struct Adapters {
    previous: HashMap<u64, (u64, u64)>,
    at: Option<Instant>,
    info: HashMap<u64, Arc<AdapterInfo>>,
}

fn wide(units: &[u16]) -> String {
    let len = units.iter().position(|&c| c == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..len])
}

fn rows() -> Vec<MIB_IF_ROW2> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: `table` is a valid out-pointer; the table is freed below with FreeMibTable.
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return Vec::new();
    }
    // SAFETY: on success the table holds NumEntries rows after its header.
    let rows = unsafe {
        let count = (*table).NumEntries as usize;
        let first = std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>();
        std::slice::from_raw_parts(first, count).to_vec()
    };
    // SAFETY: the table came from GetIfTable2 and is freed once.
    unsafe { FreeMibTable(table.cast()) };
    rows
}

fn shown(row: &MIB_IF_ROW2) -> bool {
    let flags = row.InterfaceAndOperStatusFlags._bitfield;
    row.OperStatus == IfOperStatusUp && flags & HARDWARE != 0 && flags & FILTER == 0
}

impl Adapters {
    pub fn read(&mut self) -> Vec<AdapterReading> {
        let now = Instant::now();
        let seconds = self.at.map(|at| (now - at).as_secs_f64());
        self.at = Some(now);
        let up: Vec<MIB_IF_ROW2> = rows().into_iter().filter(shown).collect();
        // SAFETY: NET_LUID_LH is a union whose Value covers all of it.
        let luid = |row: &MIB_IF_ROW2| unsafe { row.InterfaceLuid.Value };
        let changed =
            up.len() != self.info.len() || up.iter().any(|r| !self.info.contains_key(&luid(r)));
        if changed {
            let mut addresses = addresses();
            self.info = up
                .iter()
                .map(|r| {
                    let (ipv4, ipv6) = addresses.remove(&luid(r)).unwrap_or_default();
                    let connection = match r.Type {
                        ETHERNET => "Ethernet",
                        WIFI => "Wi-Fi",
                        _ => "Other",
                    };
                    let info = AdapterInfo {
                        description: wide(&r.Description),
                        connection: connection.to_owned(),
                        ipv4,
                        ipv6,
                    };
                    (luid(r), Arc::new(info))
                })
                .collect();
        }
        let mut previous = HashMap::with_capacity(up.len());
        let out = up
            .iter()
            .map(|r| {
                let key = luid(r);
                let rate = |now: u64, last: u64| match seconds {
                    Some(s) if s > 0.0 => now.saturating_sub(last) as f64 / s,
                    _ => 0.0,
                };
                let (send, receive) = match self.previous.get(&key) {
                    Some(&(out, inn)) => (rate(r.OutOctets, out), rate(r.InOctets, inn)),
                    None => (0.0, 0.0),
                };
                previous.insert(key, (r.OutOctets, r.InOctets));
                AdapterReading {
                    luid: key,
                    name: wide(&r.Alias),
                    send,
                    receive,
                    info: self.info[&key].clone(),
                }
            })
            .collect();
        self.previous = previous;
        out
    }
}

type Addresses = (Option<String>, Option<String>);

fn addresses() -> HashMap<u64, Addresses> {
    let mut out = HashMap::new();
    let mut bytes = ADDRESS_BYTES;
    for _ in 0..ADDRESS_ATTEMPTS {
        let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
        let first = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        // SAFETY: the buffer is writable for `bytes` bytes and 8-byte aligned.
        let status = unsafe {
            GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(first), &mut bytes)
        };
        if status != 0 {
            continue;
        }
        let mut adapter = first.cast_const();
        while !adapter.is_null() {
            // SAFETY: the list lies inside `buffer`, linked by Next until null.
            let a = unsafe { &*adapter };
            // SAFETY: NET_LUID_LH is a union whose Value covers all of it.
            out.insert(unsafe { a.Luid.Value }, unicast(a));
            adapter = a.Next;
        }
        break;
    }
    out
}

fn unicast(a: &IP_ADAPTER_ADDRESSES_LH) -> Addresses {
    let (mut v4, mut v6, mut link_local) = (None, None, None);
    let mut entry = a.FirstUnicastAddress;
    while !entry.is_null() {
        // SAFETY: the unicast list lies inside the same buffer, linked by Next until null.
        let e = unsafe { &*entry };
        let address = e.Address.lpSockaddr;
        if !address.is_null() {
            // SAFETY: lpSockaddr points at a SOCKADDR whose family says which layout follows.
            let family = unsafe { (*address).sa_family };
            if family == AF_INET && v4.is_none() {
                // SAFETY: an AF_INET address is a SOCKADDR_IN.
                let raw = unsafe { (*address.cast::<SOCKADDR_IN>()).sin_addr.S_un.S_addr };
                v4 = Some(Ipv4Addr::from(u32::from_be(raw)).to_string());
            } else if family == AF_INET6 {
                // SAFETY: an AF_INET6 address is a SOCKADDR_IN6.
                let ip =
                    Ipv6Addr::from(unsafe { (*address.cast::<SOCKADDR_IN6>()).sin6_addr.u.Byte });
                if ip.is_unicast_link_local() {
                    link_local.get_or_insert(ip.to_string());
                } else {
                    v6.get_or_insert(ip.to_string());
                }
            }
        }
        entry = e.Next;
    }
    (v4, v6.or(link_local))
}
