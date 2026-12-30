use std::path::PathBuf;
use std::time::Duration;

use flume::{Receiver, Sender};

use super::command::Command;
use super::event::{Event, Failure};
use super::launch::Server;
use super::link::Link;
use crate::args::ServerArgs;

const STOP_WAIT: Duration = Duration::from_secs(4);

#[derive(Clone)]
pub struct Connection {
    commands: Sender<Command>,
    ended: Receiver<()>,
}

impl Connection {
    pub fn start(runtime: PathBuf, data: PathBuf, args: ServerArgs) -> (Self, Receiver<Event>) {
        let (commands, inbox) = flume::unbounded();
        let (events, incoming) = flume::unbounded();
        let (running, ended) = flume::bounded(1);
        std::thread::Builder::new()
            .name("agent-server".into())
            .spawn(move || {
                let starting = Server::start(&runtime, &data, args);
                let reason = async_io::block_on(run(starting, inbox, events.clone(), data.clone()));
                let _ = events.send(Event::Closed { reason });
                drop(running);
            })
            .expect("start the connection thread");
        (Self { commands, ended }, incoming)
    }

    #[cfg(test)]
    pub fn by_hand() -> (Self, Receiver<Command>) {
        let (commands, inbox) = flume::unbounded();
        let (_, ended) = flume::bounded(1);
        (Self { commands, ended }, inbox)
    }

    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }

    pub fn stop(&self) {
        self.send(Command::Shutdown {});
        let _ = self.ended.recv_timeout(STOP_WAIT);
    }
}

async fn run(
    starting: impl Future<Output = Result<Server, Failure>>,
    commands: Receiver<Command>,
    events: Sender<Event>,
    data: PathBuf,
) -> Failure {
    let mut server = match starting.await {
        Ok(server) => server,
        Err(failure) => return failure,
    };
    let told = events.clone();
    server.follow_processes(move |survivors| {
        let _ = told.send(Event::Processes(survivors));
    });
    let served = match Link::open(&server, events, data).await {
        Ok(link) => link.serve(commands, &mut server).await,
        Err(message) => Err(message),
    };
    let stderr = server.stop().await;
    Failure {
        message: served.err().unwrap_or_default(),
        stderr,
    }
}
