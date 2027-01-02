use std::net::{SocketAddr, TcpStream};

use async_io::Async;
use async_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};
use async_tungstenite::tungstenite::http::{StatusCode, header};
use async_tungstenite::tungstenite::protocol::WebSocketConfig;
use async_tungstenite::tungstenite::{self, Message};
use async_tungstenite::{
    WebSocketReceiver, WebSocketSender, WebSocketStream, accept_hdr_async_with_config,
    client_async_with_config,
};
use futures::{Stream, StreamExt};

use super::paced::Paced;
use crate::seal::MAX_FRAME;

const ANY_ADDRESS: &str = "ws://harness/";
const READ_BUFFER: usize = 16 * 1024;
const MOST_UNSENT: usize = 256 * 1024;

pub type Wire = Async<TcpStream>;
pub type Mouth = WebSocketSender<Paced>;
pub type Ears = WebSocketReceiver<Paced>;

pub struct Socket(WebSocketStream<Paced>);

fn limits() -> Option<WebSocketConfig> {
    let config = WebSocketConfig::default()
        .read_buffer_size(READ_BUFFER)
        .max_write_buffer_size(MOST_UNSENT)
        .max_message_size(Some(MAX_FRAME))
        .max_frame_size(Some(MAX_FRAME));
    Some(config)
}

struct NoWebPage;

impl Callback for NoWebPage {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        if !request.headers().contains_key(header::ORIGIN) {
            return Ok(response);
        }
        let mut refused = ErrorResponse::new(None);
        *refused.status_mut() = StatusCode::FORBIDDEN;
        Err(refused)
    }
}

pub async fn next_frame<S>(messages: &mut S) -> Option<Vec<u8>>
where
    S: Stream<Item = Result<Message, tungstenite::Error>> + Unpin,
{
    loop {
        match messages.next().await?.ok()? {
            Message::Binary(frame) => return Some(frame.to_vec()),
            Message::Ping(_) | Message::Pong(_) => {}
            _ => return None,
        }
    }
}

impl Socket {
    pub async fn accept(stream: Wire) -> Option<Self> {
        stream.get_ref().set_nodelay(true).ok()?;
        let socket = accept_hdr_async_with_config(Paced::new(stream), NoWebPage, limits()).await;
        socket.ok().map(Self)
    }

    pub async fn connect(address: SocketAddr) -> Option<Self> {
        let stream = Async::<TcpStream>::connect(address).await.ok()?;
        stream.get_ref().set_nodelay(true).ok()?;
        let socket = client_async_with_config(ANY_ADDRESS, Paced::new(stream), limits()).await;
        socket.ok().map(|(socket, _)| Self(socket))
    }

    pub async fn send(&mut self, frame: Vec<u8>) -> Option<()> {
        self.0.send(Message::binary(frame)).await.ok()
    }

    pub async fn next(&mut self) -> Option<Vec<u8>> {
        next_frame(&mut self.0).await
    }

    pub fn split(self) -> (Mouth, Ears) {
        self.0.split()
    }
}
