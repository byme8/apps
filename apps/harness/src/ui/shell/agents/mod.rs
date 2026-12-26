mod agents_list;
mod choice;
mod create;
mod folder;
mod groups;
mod list;
mod organise;
mod place;
mod read;
mod send;
mod settle;
mod stop;

use gpui::{Context, Window};

use super::Shell;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::harness_call::{About, Called, HarnessCall};
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::opening::Picked;
use crate::ui::sidebar::model::{self, TITLE_LENGTH};
use groups::Change;
use read::Wanted;

const NOTHING_READ: &str = "Harness is closing, so nothing was read.";
const MOST_SHOWN: usize = 50;

#[derive(Clone, Copy)]
struct Caller {
    thread: ThreadId,
    call: u64,
}

fn on_one_line(title: &str) -> Option<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let line: String = words.join(" ").chars().take(TITLE_LENGTH).collect();
    let line = line.trim_end();
    (!line.is_empty()).then(|| line.to_string())
}

fn title_of(record: &Record) -> String {
    let title = model::title_of(record);
    on_one_line(&title).unwrap_or_else(|| model::UNTITLED.to_string())
}

fn about(record: &Record) -> About {
    About {
        thread: record.id,
        title: title_of(record),
    }
}

fn refused(why: impl Into<String>) -> Called {
    Called {
        text: why.into(),
        failed: true,
        about: None,
    }
}

fn done(text: String) -> Called {
    Called {
        text,
        failed: false,
        about: None,
    }
}

fn quoted(name: &str) -> String {
    format!("\u{201C}{name}\u{201D}")
}

fn and_more(total: usize) -> Option<String> {
    let more = total.saturating_sub(MOST_SHOWN);
    (more > 0).then(|| format!("and {more} more"))
}

fn joined<T: AsRef<str>>(names: &[T]) -> String {
    let shown: Vec<&str> = names.iter().take(MOST_SHOWN).map(AsRef::as_ref).collect();
    let shown = shown.join(", ");
    match and_more(names.len()) {
        Some(more) => format!("{shown} {more}"),
        None => shown,
    }
}

fn answer_on(connection: Option<&Connection>, Caller { thread, call }: Caller, called: Called) {
    if let Some(connection) = connection {
        connection.send(Command::Called {
            thread,
            call,
            called,
        });
    }
}

impl Shell {
    fn present_options(&self, thread: ThreadId, cx: &Context<Self>) -> Picked {
        let Some(pane) = self.panes.get(&thread) else {
            return Picked::default();
        };
        let thread = pane.read(cx).thread();
        let mut present = thread.picked().clone();
        let agreed = thread.options().agreed().iter();
        present
            .extend(agreed.filter_map(|option| Some((option.id.clone(), option.value.clone()?))));
        present
    }

    pub(super) fn harness_called(
        &mut self,
        thread: ThreadId,
        call: u64,
        what: &HarnessCall,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let caller = Caller { thread, call };
        match what {
            HarnessCall::CreateThread(wished) => {
                self.create_called(caller, wished, window, cx);
            }
            HarnessCall::ListAgents => self.agents_called(caller, cx),
            HarnessCall::StopThread { thread } => self.stop_called(caller, *thread, cx),
            HarnessCall::SettleThread { thread, below } => {
                self.settle_called(caller, *thread, *below, window, cx);
            }
            HarnessCall::ListThreads { from } => {
                let called = self.listed_for(thread, from.unwrap_or(0), cx);
                self.answer_call(caller, called);
            }
            HarnessCall::ReadThread {
                thread,
                position,
                count,
                from,
            } => {
                let wanted = Wanted::new(*thread, *position, *count, *from);
                self.read_called(caller, wanted, cx);
            }
            HarnessCall::SendMessage { thread, text } => {
                self.send_called(caller, *thread, text, window, cx);
            }
            HarnessCall::OrganiseThreads { threads, place } => {
                self.organise_called(caller, threads, place, cx);
            }
            HarnessCall::CreateGroup { name } => self.create_group_called(caller, name, cx),
            HarnessCall::EditGroup {
                group,
                name,
                notes,
                revision,
            } => {
                let change = Change {
                    name: name.as_deref(),
                    notes: notes.as_deref(),
                    revision: *revision,
                };
                self.edit_group_called(caller, group, &change, cx);
            }
        }
    }

    fn answer_call(&self, caller: Caller, called: Called) {
        answer_on(self.connection.as_ref(), caller, called);
    }

    fn listed_for(&self, caller: ThreadId, from: usize, cx: &Context<Self>) -> Called {
        if self.leaving.is_some() {
            return refused(NOTHING_READ);
        }
        let names = self.names.borrow().clone();
        let name_of = |harness: &str| names.of(harness).to_string();
        list::answer(self.store.saved(), &self.marks(cx), name_of, caller, from)
    }
}
