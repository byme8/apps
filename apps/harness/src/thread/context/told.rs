use super::look::LONGEST;
use super::{is_told, look};
use crate::harness::names::Names;
use crate::thread::transcript::Transcript;

const ROOM_FOR_STATE_AND_GO_ON: usize = 200;

fn latest(transcript: &Transcript, count: usize) -> Option<u64> {
    let last_break = transcript.last_break();
    let entries = transcript.entries().iter().rev();
    let since = entries.take_while(|entry| entry.key > last_break);
    let told = since.filter(|entry| is_told(entry));
    told.take(count.max(1)).last().map(|entry| entry.key)
}

pub fn told(
    transcript: &Transcript,
    position: Option<u64>,
    count: usize,
    from: usize,
    names: &Names,
) -> String {
    let first = transcript.last_break() + 1;
    let (position, from) = match position {
        Some(position) => (position.max(first), from),
        None => (latest(transcript, count).unwrap_or(first), 0),
    };
    let room = LONGEST - ROOM_FOR_STATE_AND_GO_ON;
    look::read_within(room, transcript, position, count, from, names)
}
