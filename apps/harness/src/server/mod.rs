mod bundle;
pub mod command;
pub mod connection;
pub mod event;
pub mod harness_call;
mod launch;
mod link;
mod lookup;
pub mod manual;
mod openings;
pub mod runtime;
pub mod small;
mod stderr;
#[cfg(test)]
mod tests;
mod tool;
mod wire;
pub mod work;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerState {
    RuntimeMissing,
    Starting,
    Running,
    Failed(String),
}
