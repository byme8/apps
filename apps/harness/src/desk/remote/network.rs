use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener};
use std::path::Path;

use harness_remote::seal::Address;
use harness_remote::wire::DeviceName;

use super::trouble::Trouble;
use crate::process;

const MOST_4: usize = 6;
const MOST_6: usize = 2;
const LOCAL: [&str; 2] = ["en", "bridge"];
const NAMES: &str = "/usr/sbin/scutil";
const UNNAMED: &str = "This Mac";

pub fn listen(port: Option<u16>) -> Result<(TcpListener, u16), Trouble> {
    let wanted = port.unwrap_or(0);
    let listener = match TcpListener::bind((Ipv6Addr::UNSPECIFIED, wanted)) {
        Err(e) if e.kind() != ErrorKind::AddrInUse => {
            TcpListener::bind((Ipv4Addr::UNSPECIFIED, wanted))
        }
        bound => bound,
    };
    let listener = listener.map_err(|e| match e.kind() {
        ErrorKind::AddrInUse => Trouble::PortTaken(wanted),
        _ => Trouble::Port(e.to_string()),
    })?;
    let at = listener.local_addr();
    let port = at.map_err(|e| Trouble::Port(e.to_string()))?.port();
    Ok((listener, port))
}

pub fn own_name() -> DeviceName {
    let asked = process::program(Path::new(NAMES))
        .args(["--get", "ComputerName"])
        .output();
    let name = asked.ok().filter(|asked| asked.status.success());
    let name = name.map(|asked| String::from_utf8_lossy(&asked.stdout).trim().to_string());
    let name = name.filter(|name| !name.is_empty());
    DeviceName::from(name.unwrap_or_else(|| UNNAMED.to_string()))
}

fn own_addresses() -> io::Result<Vec<IpAddr>> {
    let found = if_addrs::get_if_addrs()?.into_iter();
    let is_local = |name: &str| {
        !cfg!(target_os = "macos") || LOCAL.iter().any(|local| name.starts_with(local))
    };
    let found = found.filter(|one| is_local(&one.name) && !one.is_loopback());
    let mut found: Vec<IpAddr> = found.map(|one| one.ip()).collect();
    found.sort();
    found.dedup();
    Ok(found)
}

pub fn addresses(port: u16, with_loopback: bool) -> Vec<Address> {
    let found = own_addresses().unwrap_or_default();
    let is_4 = |ip: &&IpAddr| matches!(ip, IpAddr::V4(ip) if ip.is_private());
    let is_6 = |ip: &&IpAddr| matches!(ip, IpAddr::V6(ip) if !ip.is_unicast_link_local() && !ip.is_loopback());
    let loopback = with_loopback.then_some(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let near = found.iter().filter(is_4).take(MOST_4);
    let far = found.iter().filter(is_6).take(MOST_6);
    loopback
        .iter()
        .chain(near)
        .chain(far)
        .filter_map(|ip| Address::new(&ip.to_string(), port).ok())
        .collect()
}
