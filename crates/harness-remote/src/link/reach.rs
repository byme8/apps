use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

use async_io::Timer;
use futures::StreamExt;
use futures::stream::FuturesUnordered;

use super::socket::Socket;
use super::{HANDSHAKE_LIMIT, within};
use crate::seal::{Address, Call, DeviceKey, Invitation, NotLinked, PublicKey, Session};

const HEAD_START: Duration = Duration::from_millis(150);
const ONE_OF_A_NAME: Duration = Duration::from_secs(2);
const STILL_FRESH: Duration = Duration::from_secs(1);

pub struct Reached {
    pub socket: Socket,
    pub session: Session,
    pub address: Address,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Missed {
    Unpaired,
    Refused,
    Unreachable,
}

async fn look_up(address: &Address) -> Vec<SocketAddr> {
    if let Ok(ip) = address.host().parse::<IpAddr>() {
        return vec![SocketAddr::new(ip, address.port())];
    }
    let (host, port) = (address.host().to_string(), address.port());
    let (found, finding) = flume::bounded(1);
    let started = thread::Builder::new()
        .name("remote lookup".into())
        .spawn(move || {
            let addresses = (&*host, port).to_socket_addrs();
            let _ = found.send(addresses.map(Vec::from_iter).unwrap_or_default());
        });
    match started {
        Ok(_) => finding.recv_async().await.unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

async fn open(address: &Address) -> Option<Socket> {
    for place in look_up(address).await {
        if let Some(Some(socket)) = within(ONE_OF_A_NAME, Socket::connect(place)).await {
            return Some(socket);
        }
    }
    None
}

async fn shake_hands(mut socket: Socket, call: Call) -> Result<(Socket, Session), Missed> {
    let first = call.first_frame().to_vec();
    socket.send(first).await.ok_or(Missed::Refused)?;
    let reply = socket.next().await.ok_or(Missed::Refused)?;
    match call.finish(&reply) {
        Ok(session) => Ok((socket, session)),
        Err(NotLinked::Unpaired) => Err(Missed::Unpaired),
        Err(NotLinked::Refused) => Err(Missed::Refused),
    }
}

pub async fn known(
    key: &DeviceKey,
    host: &PublicKey,
    addresses: &[Address],
) -> Result<Reached, Missed> {
    let attempt = async |address: &Address| {
        let call = Call::known(key, host).map_err(|_| Missed::Refused)?;
        let socket = open(address).await.ok_or(Missed::Unreachable)?;
        shake_hands(socket, call).await
    };
    let mut attempts: FuturesUnordered<_> = (0..)
        .zip(addresses)
        .map(|(place, address)| async move {
            Timer::after(HEAD_START * place).await;
            let tried = within(HANDSHAKE_LIMIT, attempt(address)).await;
            (address, tried.unwrap_or(Err(Missed::Unreachable)))
        })
        .collect();
    let mut missed = Missed::Unreachable;
    while let Some((address, tried)) = attempts.next().await {
        match tried {
            Ok((socket, session)) => {
                return Ok(Reached {
                    socket,
                    session,
                    address: address.clone(),
                });
            }
            Err(Missed::Unpaired) => return Err(Missed::Unpaired),
            Err(Missed::Refused) => missed = Missed::Refused,
            Err(Missed::Unreachable) => {}
        }
    }
    Err(missed)
}

pub async fn pair(key: &DeviceKey, invitation: &Invitation) -> Result<Reached, Missed> {
    let mut opening: FuturesUnordered<_> = invitation
        .addresses()
        .iter()
        .map(|address| async move {
            let since = Instant::now();
            let opened = within(HANDSHAKE_LIMIT, open(address)).await;
            (address, opened.flatten(), since)
        })
        .collect();
    let mut missed = Missed::Unreachable;
    while let Some((address, opened, since)) = opening.next().await {
        let Some(socket) = opened else {
            continue;
        };
        let attempt = async {
            let call = Call::pair(key, invitation).map_err(|_| Missed::Refused)?;
            let socket = if since.elapsed() < STILL_FRESH {
                socket
            } else {
                drop(socket);
                open(address).await.ok_or(Missed::Unreachable)?
            };
            shake_hands(socket, call).await
        };
        match within(HANDSHAKE_LIMIT, attempt).await {
            Some(Ok((socket, session))) => {
                return Ok(Reached {
                    socket,
                    session,
                    address: address.clone(),
                });
            }
            Some(Err(Missed::Unreachable)) => {}
            Some(Err(_)) | None => missed = Missed::Refused,
        }
    }
    Err(missed)
}
