use std::net::TcpStream;

use async_io::Async;
use async_tungstenite::accept_hdr_async;
use async_tungstenite::tungstenite::Message;
use async_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use async_tungstenite::tungstenite::http::StatusCode;
use flume::{Receiver, Sender};
use futures::StreamExt;
use futures::future::{Either, select};
use serde::Deserialize;

use super::door::{Door, Entry};
use crate::desk::{Note, WindowName};
use crate::link::change::Batch;
use crate::link::intent::Intent;
use crate::store::images::MOST_READ;
use crate::thread::ThreadId;

type Socket = async_tungstenite::WebSocketStream<Async<TcpStream>>;

#[derive(Clone, Copy, Deserialize)]
struct Announced {
    thread: u64,
    number: u32,
    size: usize,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Said {
    Upload { upload: Announced },
    Intent(Box<Intent>),
}

struct Heard {
    window: WindowName,
    upload: Option<(Announced, Vec<u8>)>,
}

impl Heard {
    fn note(&mut self, message: Message) -> Option<Note> {
        let window = self.window;
        match message {
            Message::Text(text) => match serde_json::from_str(&text).ok()? {
                Said::Upload { upload } => {
                    let is_taken = upload.size <= MOST_READ;
                    self.upload = is_taken.then(|| (upload, Vec::with_capacity(upload.size)));
                    self.whole_upload()
                }
                Said::Intent(intent) => {
                    let intent = *intent;
                    Some(Note::Intent { window, intent })
                }
            },
            Message::Binary(piece) => {
                self.upload.as_mut()?.1.extend_from_slice(&piece);
                self.whole_upload()
            }
            _ => None,
        }
    }

    fn whole_upload(&mut self) -> Option<Note> {
        let is_whole = |(upload, bytes): &mut (Announced, Vec<u8>)| bytes.len() >= upload.size;
        let (upload, bytes) = self.upload.take_if(is_whole)?;
        Some(Note::Bytes {
            window: self.window,
            thread: ThreadId(upload.thread),
            number: upload.number,
            bytes,
        })
    }
}

pub async fn talk(stream: TcpStream, door: Door, desk: Sender<Note>) -> Option<()> {
    let mut entry = None;
    #[allow(clippy::result_large_err)]
    let checked = |request: &Request, response: Response| {
        entry = door.entry(request);
        if entry.is_some() {
            return Ok(response);
        }
        let mut refused = ErrorResponse::new(None);
        *refused.status_mut() = StatusCode::FORBIDDEN;
        Err(refused)
    };
    let stream = Async::new(stream).ok()?;
    let socket = accept_hdr_async(stream, checked).await;
    let socket = socket.ok()?;
    match entry? {
        Entry::Window(window) => {
            let (changes, waiting) = flume::unbounded();
            let send = Box::new(move |batch| changes.send(batch).is_ok());
            desk.send(Note::Subscribe { window, send }).ok()?;
            serve_window(socket, (window, waiting), desk).await
        }
        Entry::Terminal(window, watch) => {
            let (pieces, waiting) = flume::unbounded();
            let send = Box::new(move |piece| pieces.send(piece).is_ok());
            let note = Note::WatchTerminal {
                window,
                watch,
                send,
            };
            desk.send(note).ok()?;
            serve_terminal(socket, waiting).await
        }
    }
}

async fn serve_window(
    socket: Socket,
    (window, waiting): (WindowName, Receiver<Batch>),
    desk: Sender<Note>,
) -> Option<()> {
    let (mut out, mut incoming) = socket.split();
    let mut heard = Heard {
        window,
        upload: None,
    };
    loop {
        match select(waiting.recv_async(), incoming.next()).await {
            Either::Left((batch, _)) => {
                let written = serde_json::to_string(&batch.ok()?).ok()?;
                out.send(Message::text(written)).await.ok()?;
            }
            Either::Right((message, _)) => {
                if let Some(note) = heard.note(message?.ok()?) {
                    desk.send(note).ok()?;
                }
            }
        }
    }
}

async fn serve_terminal(socket: Socket, waiting: Receiver<Vec<u8>>) -> Option<()> {
    let (mut out, mut incoming) = socket.split();
    loop {
        match select(waiting.recv_async(), incoming.next()).await {
            Either::Left((Ok(piece), _)) => out.send(Message::binary(piece)).await.ok()?,
            Either::Left((Err(_), _)) => {
                out.send(Message::Close(None)).await.ok()?;
                while let Some(Ok(_)) = incoming.next().await {}
                return Some(());
            }
            Either::Right((message, _)) => {
                message?.ok()?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(heard: &mut Heard, message: Message) -> Option<(u64, u32, Vec<u8>)> {
        match heard.note(message)? {
            Note::Bytes {
                thread,
                number,
                bytes,
                ..
            } => Some((thread.0, number, bytes)),
            _ => None,
        }
    }

    fn announces(size: usize) -> Message {
        let upload = format!(r#"{{"upload":{{"thread":3,"number":7,"size":{size}}}}}"#);
        Message::text(upload)
    }

    #[test]
    fn a_picture_comes_in_pieces_with_intents_between_them() {
        let mut heard = Heard {
            window: WindowName::Main,
            upload: None,
        };
        assert_eq!(told(&mut heard, Message::binary(vec![9])), None);
        assert_eq!(told(&mut heard, announces(3)), None);
        assert_eq!(told(&mut heard, Message::binary(vec![1, 2])), None);
        let between = heard.note(Message::text(r#"{"kind":"again"}"#));
        assert!(matches!(between, Some(Note::Intent { .. })));
        let whole = told(&mut heard, Message::binary(vec![3]));
        assert_eq!(whole, Some((3, 7, vec![1, 2, 3])));
        assert_eq!(told(&mut heard, Message::binary(vec![4])), None);
        assert_eq!(told(&mut heard, announces(0)), Some((3, 7, Vec::new())));

        assert_eq!(told(&mut heard, announces(MOST_READ + 1)), None);
        assert_eq!(told(&mut heard, Message::binary(vec![1])), None);
    }
}
