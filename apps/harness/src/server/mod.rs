mod bundle;
pub mod command;
pub mod connection;
pub mod event;
mod launch;
mod link;
pub mod manual;
mod openings;
pub mod runtime;
mod stderr;
#[cfg(test)]
mod tests;
mod tool;
mod wire;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerState {
    RuntimeMissing,
    Starting,
    Running,
    Failed(String),
}
