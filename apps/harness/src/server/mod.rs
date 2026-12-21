mod bundle;
pub mod command;
pub mod connection;
pub mod event;
mod launch;
mod link;
pub mod manual;
pub mod runtime;
mod stderr;
mod wire;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerState {
    RuntimeMissing,
    Starting,
    Running,
    Failed(String),
}
