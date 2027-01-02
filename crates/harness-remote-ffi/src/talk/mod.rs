mod from_wire;
mod held;
mod reading;
mod rows;

pub use reading::{OpenThread, Reading, Told};
pub use rows::{
    TalkAsked, TalkAsks, TalkEntry, TalkOutcome, TalkPhase, TalkProgress, TalkReceipt, TalkRow,
    TalkStanding, TalkStep, TalkTool, TalkVoice,
};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TalkNews {
    pub thread: u64,
    pub is_whole: bool,
    pub entries: Vec<TalkEntry>,
    pub gone: Vec<u64>,
    pub standing: Option<TalkStanding>,
    pub has_earlier: bool,
}
