use std::collections::VecDeque;

use serde_json::Value;

use super::check::check;
use super::merge::merge;
use super::request::{Part, SmallRequest, parts};
use super::{Topic, reach};
use crate::server::small::SmallFailure;
use crate::thread::Thread;
use crate::thread::context::note::Why;
use crate::thread::context::{Context, Earlier, compacted, cut_short, whole};

pub struct Run {
    asked: Option<u64>,
    parts: VecDeque<Part>,
    done: usize,
    total: usize,
    entries: usize,
    since: u64,
    found: Vec<Topic>,
    why: Option<Why>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preparing {
    pub part: usize,
    pub parts: usize,
    pub entries: usize,
}

pub enum Step {
    Leave(Option<Context>),
    Ask(SmallRequest),
}

enum Next {
    Leave(Option<Context>),
    Start(Run),
    GoOn,
}

impl Run {
    fn new(parts: Vec<Part>, entries: usize, since: u64, found: Vec<Topic>) -> Self {
        Self {
            asked: None,
            done: 0,
            total: parts.len(),
            parts: parts.into(),
            entries,
            since,
            found,
            why: None,
        }
    }

    fn ask(&mut self, number: u64) -> Option<SmallRequest> {
        let request = self.parts.front()?.request(number, &self.found);
        self.asked = Some(number);
        Some(request)
    }
}

impl Thread {
    pub fn offer_small(&mut self, room: Option<usize>) {
        self.small_room = room;
    }

    pub fn preparing(&self) -> Option<Preparing> {
        let run = self.sent.as_ref()?.run.as_ref();
        run.filter(|run| run.asked.is_some()).map(|run| Preparing {
            part: run.done + 1,
            parts: run.total,
            entries: run.entries,
        })
    }

    fn next(&self) -> Next {
        let Some(earlier) = self.earlier() else {
            return Next::Leave(None);
        };
        let told = earlier.told();
        if told.is_empty() || self.is_clearing() {
            return Next::Leave(None);
        }
        let frame = earlier.frame();
        if let Some(context) = whole(&told, frame) {
            return Next::Leave(Some(context));
        }
        let Some(room) = self.small_room else {
            return Next::Leave(Some(cut_short(&told, frame, None)));
        };
        let since = self.transcript.last_break();
        let run = self.sent.as_ref().and_then(|sent| sent.run.as_ref());
        if let Some(run) = run.filter(|run| run.since == since) {
            if let Some(why) = &run.why {
                return Next::Leave(Some(cut_short(&told, frame, Some(why.clone()))));
            }
            if !run.parts.is_empty() {
                return Next::GoOn;
            }
        }
        let topics = self.topics.list();
        let after = earlier.after;
        let unread = Earlier {
            after: reach(topics).max(since),
            knows: None,
            ..earlier
        };
        let unread = unread.told();
        if unread.is_empty() {
            return Next::Leave(Some(compacted(&told, topics, after, frame)));
        }
        let parts = parts(&unread, frame.names, room);
        Next::Start(Run::new(parts, unread.len(), since, topics.to_vec()))
    }

    pub(in crate::thread) fn prepare(&mut self) -> Step {
        let next = self.next();
        let Some(sent) = &mut self.sent else {
            return Step::Leave(None);
        };
        match next {
            Next::Leave(context) => return Step::Leave(context),
            Next::Start(run) => sent.run = Some(run),
            Next::GoOn => {}
        }
        self.counted += 1;
        let asked = sent.run.as_mut().and_then(|run| run.ask(self.counted));
        match asked {
            Some(request) => {
                sent.is_held = true;
                Step::Ask(request)
            }
            None => Step::Leave(None),
        }
    }

    pub(in crate::thread) fn small_answered(
        &mut self,
        number: u64,
        outcome: Result<Value, SmallFailure>,
    ) {
        let run = self.sent.as_mut().and_then(|sent| sent.run.as_mut());
        let Some(run) = run.filter(|run| run.asked == Some(number)) else {
            return;
        };
        run.asked = None;
        let Some(part) = run.parts.pop_front() else {
            return;
        };
        let answer = match outcome {
            Ok(answer) => check(answer, &part.positions, &run.found).ok_or(Why::Senseless),
            Err(failure) => Err(Why::Failed(failure)),
        };
        match answer {
            Ok(answer) => {
                merge(&mut run.found, &part.positions, answer);
                run.done += 1;
                if !part.ends_within && run.since == self.transcript.last_break() {
                    self.topics.replace(run.found.clone());
                }
            }
            Err(why) => run.why = Some(why),
        }
    }
}
