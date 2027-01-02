use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::Shown;

#[derive(Default)]
struct Shared {
    streams: Mutex<Vec<TcpStream>>,
    passed: Mutex<Vec<u8>>,
    is_stalled: AtomicBool,
}

pub struct Proxy {
    pub port: u16,
    shared: Arc<Shared>,
}

fn pass(mut from: TcpStream, mut to: TcpStream, shared: &Shared) {
    let mut piece = [0; 16 * 1024];
    while let Ok(length @ 1..) = from.read(&mut piece) {
        while shared.is_stalled.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(20));
        }
        if let Ok(mut passed) = shared.passed.lock() {
            passed.extend_from_slice(&piece[..length]);
        }
        if to.write_all(&piece[..length]).is_err() {
            break;
        }
    }
    let _ = to.shutdown(Shutdown::Both);
}

impl Proxy {
    pub fn start(target: u16) -> Shown<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let shared = Arc::new(Shared::default());
        let inner = shared.clone();
        thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let Ok(host) = TcpStream::connect((Ipv4Addr::LOCALHOST, target)) else {
                    continue;
                };
                let ends = [client.try_clone(), host.try_clone()];
                let [Ok(client_end), Ok(host_end)] = ends else {
                    continue;
                };
                if let Ok(mut streams) = inner.streams.lock() {
                    streams.extend([client.try_clone(), host.try_clone()].into_iter().flatten());
                }
                let (there, back) = (inner.clone(), inner.clone());
                thread::spawn(move || pass(client, host, &there));
                thread::spawn(move || pass(host_end, client_end, &back));
            }
        });
        Ok(Self { port, shared })
    }

    pub fn cut(&self) {
        if let Ok(mut streams) = self.shared.streams.lock() {
            for stream in streams.drain(..) {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }

    pub fn stall(&self, is_stalled: bool) {
        self.shared.is_stalled.store(is_stalled, Ordering::Relaxed);
    }

    pub fn has_passed(&self, text: &str) -> (usize, bool) {
        let passed = self.shared.passed.lock().map(|passed| passed.clone());
        let passed = passed.unwrap_or_default();
        let is_seen = passed
            .windows(text.len())
            .any(|part| part == text.as_bytes());
        (passed.len(), is_seen)
    }
}
