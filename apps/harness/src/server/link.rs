mod pictures;

use std::collections::HashMap;
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;

use async_io::Async;
use async_tungstenite::tungstenite::client::IntoClientRequest;
use async_tungstenite::tungstenite::http::header::{AUTHORIZATION, HeaderValue};
use async_tungstenite::tungstenite::{self, Message};
use async_tungstenite::{WebSocketStream, client_async};
use flume::{Receiver, Sender};
use futures::StreamExt;
use futures::future::{Either, select};
use serde_json::Value;

use super::command::Command;
use super::event::Event;
use super::launch::Server;
use super::manual::ManualEvent;
use super::openings::Openings;
use super::wire::{
    self, Envelope, Frame, ManualFrame, ManualUpdate, PROTOCOL_VERSION, Request, WireError,
};

const LOST: &str = "The agent server has stopped.";
const NOT_UNDERSTOOD: &str = "The agent server sent something not understood.";
const UNREADABLE_ANSWER: &str = "The answer of the agent server could not be read.";

pub struct Link {
    socket: WebSocketStream<Async<TcpStream>>,
    waiting: HashMap<u64, Command>,
    openings: Openings,
    last: u64,
    events: Sender<Event>,
    data: PathBuf,
}

enum Next {
    Command(Option<Command>),
    Frame(Option<Result<Message, tungstenite::Error>>),
}

impl Link {
    pub async fn open(
        server: &Server,
        events: Sender<Event>,
        data: PathBuf,
    ) -> Result<Self, String> {
        let unreachable = |e: String| format!("The agent server cannot be reached: {e}");
        let address = (Ipv4Addr::LOCALHOST, server.port);
        let mut request = format!("ws://{}:{}/", address.0, address.1)
            .into_client_request()
            .map_err(|e| unreachable(e.to_string()))?;
        let mut token = HeaderValue::try_from(format!("Bearer {}", server.token))
            .map_err(|e| unreachable(e.to_string()))?;
        token.set_sensitive(true);
        request.headers_mut().insert(AUTHORIZATION, token);
        let stream = Async::<TcpStream>::connect(address)
            .await
            .map_err(|e| unreachable(e.to_string()))?;
        let (socket, _) = client_async(request, stream)
            .await
            .map_err(|e| unreachable(e.to_string()))?;
        Ok(Self {
            socket,
            waiting: HashMap::new(),
            openings: Openings::default(),
            last: 0,
            events,
            data,
        })
    }

    async fn call(&mut self, command: Command) -> Result<(), String> {
        self.last += 1;
        let id = self.last;
        let request = Request {
            id,
            command: &command,
        };
        let frame = serde_json::to_string(&request).map_err(|e| e.to_string())?;
        self.openings.sent(id, &command);
        if let Command::Create { thread, .. } | Command::Resume { thread, .. } = &command {
            let _ = self.events.send(Event::Opening { thread: *thread });
        }
        self.waiting.insert(id, command);
        let sent = self.socket.send(Message::text(frame)).await;
        sent.map_err(|_| LOST.to_string())
    }

    pub async fn serve(
        mut self,
        commands: Receiver<Command>,
        server: &mut Server,
    ) -> Result<(), String> {
        self.call(Command::Hello {
            version: PROTOCOL_VERSION,
        })
        .await?;
        loop {
            let next = match select(commands.recv_async(), self.socket.next()).await {
                Either::Left((command, _)) => Next::Command(command.ok()),
                Either::Right((frame, _)) => Next::Frame(frame),
            };
            match next {
                Next::Command(None | Some(Command::Shutdown {})) => {
                    return self.call(Command::Shutdown {}).await;
                }
                Next::Command(Some(Command::EndProcess { pid })) => server.end_process(pid),
                Next::Command(Some(Command::EndShells { shells })) => server.end_shells(&shells),
                Next::Command(Some(command)) => self.call(command).await?,
                Next::Frame(Some(Ok(Message::Text(frame)))) => self.receive(&frame).await?,
                Next::Frame(Some(Ok(Message::Close(_)) | Err(_)) | None) => {
                    return Err(LOST.to_string());
                }
                Next::Frame(Some(Ok(_))) => {}
            }
        }
    }

    async fn receive(&mut self, frame: &str) -> Result<(), String> {
        let (id, outcome) = match serde_json::from_str(frame) {
            Ok(Frame::Update(mut said)) => {
                pictures::keep(&self.data, said.thread, &mut said.update);
                let _ = self.events.send(Event::Update {
                    thread: said.thread,
                    update: said.update,
                });
                return Ok(());
            }
            Ok(Frame::Manual(ManualFrame {
                thread,
                update: ManualUpdate::Heard(now),
            })) => {
                let heard = ManualEvent::Heard { thread, now };
                let _ = self.events.send(Event::Manual(heard));
                return Ok(());
            }
            Ok(Frame::Answer { id, result }) => (id, Ok(result)),
            Ok(Frame::Refusal { id, error }) => (id, Err(error)),
            Err(_) => return self.skip(frame).await,
        };
        self.answered(id, outcome)
    }

    fn answered(&mut self, id: u64, outcome: Result<Value, WireError>) -> Result<(), String> {
        let Some(command) = self.waiting.remove(&id) else {
            return Ok(());
        };
        self.openings.answered(id, &command);
        if self.openings.is_stale(id, &command) {
            return Ok(());
        }
        let event = match (command, outcome) {
            (Command::Hello { .. }, Err(refused)) => return Err(refused.message),
            (Command::Hello { .. } | Command::Refresh {}, outcome) => Some(wire::offered(outcome)?),
            (command, outcome) => wire::answered(command, outcome),
        };
        if let Some(event) = event {
            let _ = self.events.send(event);
        }
        Ok(())
    }

    async fn skip(&mut self, unreadable: &str) -> Result<(), String> {
        let envelope = serde_json::from_str(unreadable).map_err(|_| NOT_UNDERSTOOD.to_string())?;
        match envelope {
            Envelope { id: Some(id), .. } => {
                eprintln!("the agent server sent an answer that could not be read");
                self.answered(id, Err(WireError::new(UNREADABLE_ANSWER)))
            }
            Envelope {
                thread: Some(thread),
                ..
            } if self.openings.is_closing(thread) => Ok(()),
            Envelope {
                thread: Some(thread),
                event: Some(name),
                ..
            } => {
                eprintln!("the agent server sent an event {name} that could not be read");
                if let Some(event) = wire::unreadable(thread, &name) {
                    let _ = self.events.send(event);
                    self.call(Command::Interrupt { thread }).await?;
                }
                Ok(())
            }
            Envelope { .. } => Err(NOT_UNDERSTOOD.into()),
        }
    }
}
