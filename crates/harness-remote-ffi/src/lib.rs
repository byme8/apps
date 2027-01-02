mod acts;
mod error;
mod markdown;
mod remote;
mod talk;
mod threads;

pub use acts::{SendEnd, most_text, new_id};
pub use error::RemoteError;
pub use markdown::{Align, Block, Item, Parsed, Span, Style, markdown};
pub use remote::{Mac, RemoteEnd, RemoteEvent, RemoteEvents, RemoteLink, new_key};
pub use talk::{
    OpenThread, TalkAsked, TalkAsks, TalkEntry, TalkNews, TalkOutcome, TalkPhase, TalkProgress,
    TalkReceipt, TalkRow, TalkStanding, TalkStep, TalkTool, TalkVoice,
};
pub use threads::{ThreadMark, ThreadRow, ThreadSection};

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
