use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const NETWORK_BYTES: usize = 8;
const HOST_BITS: u32 = 64;

fn is_near_4(from: Ipv4Addr) -> bool {
    let [first, second, ..] = from.octets();
    let is_shared = first == 100 && second & 0b1100_0000 == 64;
    from.is_loopback() || from.is_private() || from.is_link_local() || is_shared
}

fn is_near_6(from: Ipv6Addr) -> bool {
    from.is_loopback() || from.is_unicast_link_local() || from.is_unique_local()
}

pub fn network_of(from: IpAddr) -> IpAddr {
    match from.to_canonical() {
        IpAddr::V6(from) => {
            let network = u128::from(from) >> HOST_BITS << HOST_BITS;
            IpAddr::V6(network.into())
        }
        from => from,
    }
}

pub fn is_near(from: IpAddr, ours: IpAddr) -> bool {
    match (from.to_canonical(), ours.to_canonical()) {
        (IpAddr::V4(from), _) => is_near_4(from),
        (IpAddr::V6(from), IpAddr::V6(ours)) => {
            let is_same_network = from.octets()[..NETWORK_BYTES] == ours.octets()[..NETWORK_BYTES];
            is_near_6(from) || is_same_network
        }
        (IpAddr::V6(from), IpAddr::V4(_)) => is_near_6(from),
    }
}
