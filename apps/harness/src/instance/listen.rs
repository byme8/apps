use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use flume::{Receiver, Sender};
use serde_json::Value;

use super::{LONGEST_LINE, Place, REPLY_WAIT, Reply, Request, VERSION, Wants, token};
use crate::state_file;

const ANSWER_WAIT: Duration = Duration::from_millis(800);

pub struct Asked {
    pub wants: Wants,
    reply: Sender<Reply>,
}

impl Asked {
    pub fn is_awaited(&self) -> bool {
        !self.reply.is_disconnected()
    }

    pub fn done(&self) {
        self.answer(Reply::Done);
    }

    pub fn answer(&self, reply: Reply) {
        let _ = self.reply.send(reply);
    }
}

pub fn listen(place: &Path) -> io::Result<Receiver<Asked>> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let token = token()?;
    let port = listener.local_addr()?.port();
    let written = serde_json::to_string(&Place {
        port,
        token: token.clone(),
    })?;
    state_file::write(place, &written)?;
    let (asks, requests) = flume::unbounded();
    std::thread::Builder::new()
        .name("harness-instance".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if asks.is_disconnected() {
                    return;
                }
                let _ = serve(stream, &token, &asks);
            }
        })?;
    Ok(requests)
}

fn serve(mut stream: TcpStream, token: &str, asks: &Sender<Asked>) -> io::Result<()> {
    stream.set_read_timeout(Some(REPLY_WAIT))?;
    stream.set_write_timeout(Some(REPLY_WAIT))?;
    let mut line = String::new();
    BufReader::new((&stream).take(LONGEST_LINE)).read_line(&mut line)?;
    let Some(reply) = answer(&line, token, asks) else {
        return Ok(());
    };
    let mut reply = serde_json::to_string(&reply)?;
    reply.push('\n');
    stream.write_all(reply.as_bytes())
}

fn answer(line: &str, token: &str, asks: &Sender<Asked>) -> Option<Reply> {
    let request: Value = serde_json::from_str(line).ok()?;
    if request.get("token").and_then(Value::as_str) != Some(token) {
        return None;
    }
    let wants = match serde_json::from_value(request) {
        Ok(Request {
            version: VERSION,
            wants,
            ..
        }) => wants,
        _ => return Some(Reply::NotSupported),
    };
    let (reply, replied) = flume::bounded(1);
    asks.send(Asked { wants, reply }).ok()?;
    replied.recv_timeout(ANSWER_WAIT).ok()
}
