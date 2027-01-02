use super::{Caller, done, joined, place, refused};
use crate::desk::Desk;
use crate::server::harness_call::WishedPlace;
use crate::store::record::Saved;
use crate::store::tree::{Moved, Place};
use crate::thread::ThreadId;

const CLOSING: &str = "Harness is closing, so nothing was moved.";
const GONE: &str = "This thread is not in Harness any more, so nothing was moved.";
const NONE: &str = "Give at least one thread, so nothing was moved.";
const SO: &str = "so nothing was moved";

fn numbers(threads: &[ThreadId]) -> String {
    let numbers: Vec<String> = threads.iter().map(|id| id.0.to_string()).collect();
    joined(&numbers)
}

fn unusable(saved: &Saved, threads: &[ThreadId]) -> Option<String> {
    if let Some(main) = saved.apparatus.main.filter(|main| threads.contains(main)) {
        return Some(place::is_main(main, SO));
    }
    let mut listed = threads.to_vec();
    listed.sort_by_key(|id| id.0);
    listed.dedup();
    let started = |id: &ThreadId| {
        let mut threads = saved.threads.iter();
        let record = threads.find(|record| record.id == *id)?;
        Some(record.started)
    };
    let (unknown, known): (Vec<ThreadId>, Vec<ThreadId>) =
        listed.into_iter().partition(|id| started(id).is_none());
    if !unknown.is_empty() {
        let missing = match unknown.len() {
            1 => "is no thread",
            _ => "are no threads",
        };
        let numbers = numbers(&unknown);
        return Some(format!(
            "There {missing} {numbers}, {SO}. list_threads shows all of them."
        ));
    }
    let mut waiting = known;
    waiting.retain(|id| started(id) == Some(false));
    let numbers = numbers(&waiting);
    match waiting.len() {
        0 => None,
        1 => Some(format!("Thread {numbers} has not been started yet, {SO}.")),
        _ => Some(format!(
            "Threads {numbers} have not been started yet, {SO}."
        )),
    }
}

fn target(saved: &Saved, place: Place, moved: usize) -> String {
    match place {
        Place::Under(parent) => format!("under thread {}", parent.0),
        Place::Group(group) => format!("to the group {}", place::group_name(saved, group)),
        Place::Folder if moved == 1 => "to the top level of its folder".to_string(),
        Place::Folder => "to the top level of their folders".to_string(),
    }
}

fn first_line(saved: &Saved, place: Place, result: &Moved) -> String {
    let moved = result.moved;
    match (moved, result.already) {
        (0, 1) => return "It is there already.".to_string(),
        (0, _) => return "They are all there already.".to_string(),
        _ => {}
    }
    let (threads, them) = match moved {
        1 => ("thread", "it"),
        _ => ("threads", "them"),
    };
    let along = match result.along {
        0 => String::new(),
        along => format!(", and {along} below {them} went along"),
    };
    let already = match result.already {
        0 => String::new(),
        1 => " 1 was there already.".to_string(),
        already => format!(" {already} were there already."),
    };
    let to = target(saved, place, moved);
    format!("Moved {moved} {threads} {to}{along}.{already}")
}

fn told(saved: &Saved, place: Place, result: &Moved) -> String {
    let first = first_line(saved, place, result);
    let stay = match result.kept_below.len() {
        0 => return first,
        1 => "is below another one of it and stays there",
        _ => "are below another one of it and stay there",
    };
    let numbers = numbers(&result.kept_below);
    format!("{first}\nOf your list, {numbers} {stay}.")
}

impl Desk {
    fn organised(
        &mut self,
        caller: ThreadId,
        threads: &[ThreadId],
        wished: &WishedPlace,
    ) -> Result<String, String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        self.store.thread(caller).ok_or(GONE)?;
        if threads.is_empty() {
            return Err(NONE.to_string());
        }
        let saved = self.store.saved();
        if let Some(why) = unusable(saved, threads) {
            return Err(why);
        }
        let place = place::agreed(saved, wished, SO)?;
        match self.regroup(|saved| saved.place_all(threads, place)) {
            Ok(moved) => Ok(told(self.store.saved(), place, &moved)),
            Err((thread, _)) => Err(format!(
                "Thread {} cannot go under itself or a thread below it, {SO}.",
                thread.0
            )),
        }
    }

    pub(super) fn organise_called(
        &mut self,
        caller: Caller,
        threads: &[ThreadId],
        wished: &WishedPlace,
    ) {
        let organised = self.organised(caller.thread, threads, wished);
        self.answer_call(caller, organised.map_or_else(refused, done));
    }
}
