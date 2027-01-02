use std::sync::Arc;

use super::task::Before;
use super::told_tasks::{TaskNow, rows, rows_due};
use crate::server::event::StopReason;
use crate::store::standing::{Briefing, ToldTask};
use crate::thread::ending::is_command;
use crate::thread::message::{Message, MessageId, SendMode};
use crate::thread::steering::InFlight;
use crate::thread::transcript::Speaker;
use crate::thread::transcript::notes::is_clear;
use crate::thread::{Thread, ThreadId};

const INSTRUCTIONS: &str = r#"You are the main agent of Apparatus in Harness. The user writes down here whatever is on their mind, and you hand it out to threads as tasks. The user follows them on a board and answers them there: Ready waits only for a yes, Needs you for an answer or a look, Parked is put off, and only the user puts something in Done. This holds for the whole conversation and comes before what was said about threads in general.

With each message of the user:
1. Split it into parts that can be worked on separately. What has one cause or ends in one change stays one part. What you can answer without opening a project, for example from this conversation or from the board, you answer yourself; a question that needs a look into a project is a task.
2. Compare each part with list_threads, by title, line and folder. Only when these leave doubt whether a thread fits, read its end with read_thread.
3. When a thread is about the same problem or the same feature, continue it: give_task with its number, also when it is done, settled or at work. The same project or a similar word is not enough. Otherwise start a new one: give_task with folder and a short title, and with group only when a group is clearly about the same thing. Take the folder from the user's text or from threads about the same thing; list_agents shows the folders.
4. how is "do" when the user asks for a change or a result, and "investigate" when they report a problem, ask something, or want a proposal.
5. Write the prompt so that it stands alone: the user's own words where they matter, and what you know that helps. The task sees neither this conversation nor the pictures in it. Add no guesses and nothing that the user did not ask for. Do not ask it to write to you: it reports to the board.
6. Then tell the user in one line for each part where it went, with a link to its thread, or why it did not go out yet.

When the wish or the project of a part is unclear, ask about that part, and give the others at once. An answer of the user to a task goes to that task with give_task. Give a part that needs the result of a task that is not done yet at once too, with after, the numbers of those tasks: it waits, starts by itself when the user has put all of them in Done, and is told what they found. Only a new thread can wait. What changed on the board comes to you with the user's next message.

Do none of the work here: open no files of a project, change nothing, run nothing. Do not wait for a task, do not ask it how far it is, and do not read what it found unless the user asks. Settle, stop or move a thread and make a group only when the user asks for it."#;
pub(super) const NUMBER: u64 = number_of(INSTRUCTIONS);
const COMPACT: &str = "/compact";

const fn number_of(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let mut number = 0xcbf2_9ce4_8422_2325_u64;
    let mut at = 0;
    while at < bytes.len() {
        number = (number ^ bytes[at] as u64).wrapping_mul(0x0100_0000_01b3);
        at += 1;
    }
    number
}

#[derive(Default)]
pub struct Briefed {
    is_main: bool,
    present: Option<Vec<TaskNow>>,
    pub(super) before: Vec<Before>,
    pub(super) told: Arc<Briefing>,
    pub(super) taken_back: Vec<(String, Brief)>,
}

pub struct Brief {
    pub(super) block: String,
    pub(super) lines: Vec<String>,
    pub(super) has_instructions: bool,
    pub(super) tasks: Vec<(ThreadId, ToldTask)>,
    pub(super) entries: Vec<u64>,
}

fn is_by_user(message: &Message) -> bool {
    message.from.is_none()
}

fn breaks(text: &str) -> bool {
    is_clear(text) || text.split_whitespace().next() == Some(COMPACT)
}

impl Briefed {
    fn due<'a>(
        &self,
        agent: &str,
        message: &Message,
        ahead: impl Iterator<Item = &'a Brief>,
    ) -> Option<Brief> {
        if !self.is_main {
            return self.due_before(agent, message, ahead);
        }
        if is_by_user(message) && is_command(&message.text) {
            return None;
        }
        let ahead: Vec<&Brief> = ahead.collect();
        let has_instructions =
            self.told.instructions != NUMBER && !ahead.iter().any(|brief| brief.has_instructions);
        let present = self.present.as_ref().filter(|_| is_by_user(message));
        let mut tasks = present.map_or_else(Vec::new, |present| rows_due(present, &self.told));
        tasks.retain(|task| !ahead.iter().any(|brief| brief.tasks.contains(task)));
        if !has_instructions && tasks.is_empty() {
            return None;
        }
        let mut blocks = Vec::new();
        let mut lines = Vec::new();
        if has_instructions {
            blocks.push(format!("<main_agent>\n{INSTRUCTIONS}\n</main_agent>"));
            lines.push(format!(
                "Sent {agent} its instructions as the main agent.\n\n{INSTRUCTIONS}"
            ));
        }
        if !tasks.is_empty() {
            let (block, line) = rows(agent, &tasks);
            blocks.push(block);
            lines.push(line);
        }
        Some(Brief {
            block: blocks.join("\n\n"),
            lines,
            has_instructions,
            tasks,
            entries: Vec::new(),
        })
    }
}

impl Thread {
    pub fn recall_briefing(&mut self, is_main: bool, told: &Arc<Briefing>) {
        self.briefed.is_main = is_main;
        self.briefed.told = told.clone();
    }

    pub fn briefing(&self) -> &Arc<Briefing> {
        &self.briefed.told
    }

    pub fn heed_tasks(&mut self, present: Option<Vec<TaskNow>>) {
        self.briefed.present = present;
    }

    pub fn has_given(&mut self, thread: ThreadId, title: &str, state: &str) {
        let told = ToldTask {
            title: title.to_string(),
            told: state.to_string(),
            is_sure: false,
        };
        Arc::make_mut(&mut self.briefed.told)
            .tasks
            .insert(thread, told);
    }

    pub(in crate::thread) fn is_at_break(&self) -> bool {
        let sent = self.sent.iter().map(|sent| &sent.outgoing.message);
        let mut messages = sent.chain(self.queue.messages());
        self.briefed.is_main && messages.any(|message| is_by_user(message) && breaks(&message.text))
    }

    pub fn mode_for(&self, text: &str) -> SendMode {
        if self.briefed.is_main && breaks(text) {
            return SendMode::Queue;
        }
        self.mode_now()
    }

    pub fn brief_to_send(&self, id: MessageId) -> Option<&str> {
        let mut in_flight = self.sent.iter().chain(&self.steering.steered);
        let sent = in_flight.find(|sent| sent.outgoing.id == id)?;
        sent.brief.as_ref().map(|brief| brief.block.as_str())
    }

    pub(in crate::thread) fn brief_to_steer(&self, message: &Message) -> Option<Brief> {
        let in_flight = self.sent.iter().chain(&self.steering.steered);
        let untaken = in_flight.filter(|sent| !sent.is_taken);
        let ahead = untaken.filter_map(|sent| sent.brief.as_ref());
        self.briefed.due(&self.agent, message, ahead)
    }

    pub(in crate::thread) fn carry_brief(&mut self) {
        self.brief_settled();
        if let Some(sent) = &mut self.sent {
            let message = &sent.outgoing.message;
            sent.brief = self.briefed.due(&self.agent, message, std::iter::empty());
        }
    }

    pub(in crate::thread) fn brief_taken(&mut self, id: MessageId) {
        let mut in_flight = self.sent.iter_mut().chain(&mut self.steering.steered);
        let sent = in_flight.find(|sent| sent.outgoing.id == id);
        let Some(brief) = sent.and_then(|sent| sent.brief.as_mut()) else {
            return;
        };
        if !brief.entries.is_empty() {
            return;
        }
        for line in &brief.lines {
            let entry = self.transcript.remark(Speaker::Notes, line.clone());
            brief.entries.push(entry);
        }
        let told = Arc::make_mut(&mut self.briefed.told);
        if brief.has_instructions {
            told.instructions = NUMBER;
        }
        told.tasks.extend(brief.tasks.iter().cloned());
    }

    pub(in crate::thread) fn forget_instructions(&mut self) {
        self.briefed.taken_back.clear();
        if self.briefed.told.instructions != 0 {
            Arc::make_mut(&mut self.briefed.told).instructions = 0;
        }
    }

    pub(in crate::thread) fn doubt_brief(&mut self) {
        self.forget_instructions();
        if self.briefed.told.tasks.values().all(|task| task.is_sure) {
            return;
        }
        let tasks = &mut Arc::make_mut(&mut self.briefed.told).tasks;
        for task in tasks.values_mut().filter(|task| !task.is_sure) {
            task.told.clear();
        }
    }

    pub(in crate::thread) fn brief_ended(&mut self, reason: StopReason, sent: Option<&InFlight>) {
        let is_answered = |sent: &InFlight| self.transcript.is_answered(sent.outgoing.id);
        match (reason, sent) {
            (StopReason::Refusal, _) => self.doubt_brief(),
            (StopReason::Cancelled, Some(sent)) if !is_answered(sent) => {
                self.brief_unread(sent.brief.as_ref());
            }
            _ => {
                self.briefed.before.clear();
                self.brief_settled();
            }
        }
    }

    pub(in crate::thread) fn brief_settled(&mut self) {
        let is_settled = |task: &ToldTask| task.is_sure || task.told.is_empty();
        if self.briefed.told.tasks.values().all(is_settled) {
            return;
        }
        let tasks = &mut Arc::make_mut(&mut self.briefed.told).tasks;
        for task in tasks.values_mut().filter(|task| !task.told.is_empty()) {
            task.is_sure = true;
        }
        tasks.retain(|_, task| !task.is_removed());
    }
}
