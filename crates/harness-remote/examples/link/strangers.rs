use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use async_tungstenite::tungstenite::{Message, client};

use super::Shown;
use super::process::Clock;

fn connect(port: u16) -> Shown<TcpStream> {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    Ok(stream)
}

fn rest_of(mut stream: TcpStream) -> Shown<usize> {
    let mut rest = Vec::new();
    match stream.read_to_end(&mut rest) {
        Ok(length) => Ok(length),
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => Ok(rest.len()),
        Err(error) => Err(error.into()),
    }
}

pub fn plain(clock: Clock, port: u16, first: Option<&[u8]>) -> Shown {
    let since = Instant::now();
    let stream = connect(port)?;
    let (mut socket, _) = client("ws://harness/", stream.try_clone()?)?;
    if let Some(first) = first {
        socket.send(Message::binary(first.to_vec()))?;
    }
    let said = if first.is_some() {
        "129 wrong bytes"
    } else {
        "nothing"
    };
    let length = rest_of(stream)?;
    let seconds = since.elapsed().as_secs_f32();
    let text =
        format!("plain WebSocket, says {said}: {length} bytes back, closed after {seconds:.2} s");
    clock.print("stranger", &text);
    Ok(())
}

pub fn http(clock: Clock, port: u16) -> Shown {
    let mut stream = connect(port)?;
    stream.write_all(b"GET / HTTP/1.1\r\nHost: mac\r\n\r\n")?;
    let length = rest_of(stream)?;
    clock.print(
        "stranger",
        &format!("plain HTTP: {length} bytes back, closed"),
    );
    Ok(())
}

pub fn slow(clock: Clock, port: u16) -> JoinHandle<()> {
    thread::spawn(move || {
        let since = Instant::now();
        let Ok(mut stream) = connect(port) else {
            return;
        };
        let request = b"GET / HTTP/1.1\r\nHost: mac\r\nUpgrade: websocket\r\n".iter();
        for byte in request.cycle() {
            thread::sleep(Duration::from_millis(100));
            if stream.write_all(&[*byte]).is_err() {
                break;
            }
        }
        let seconds = since.elapsed().as_secs_f32();
        clock.print(
            "stranger",
            &format!("one byte each 0.1 s: closed after {seconds:.1} s"),
        );
    })
}

pub fn silent(port: u16, count: usize) -> Vec<TcpStream> {
    (0..count).filter_map(|_| connect(port).ok()).collect()
}
