use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::agents::Caller;
use super::pins::pin_shown;
use super::timers::Purpose;
use super::{Desk, Note, aside};
use crate::pages::pack::{Packed, pack};
use crate::server::command::Command;
use crate::server::harness_call::{Called, HarnessCall, ShownPage};
use crate::store::pages::{self, PageFile};
use crate::thread::ThreadId;
use crate::thread::transcript::page::Page;

pub(super) const LONGEST: Duration = Duration::from_secs(8);
const FIRST_HEIGHT: u32 = 240;
const MOST_NAMED: usize = 20;
pub(super) const STOPPED: &str = "The user stopped you, so nothing was shown.";
pub(super) const LEAVES: &str = "Harness is quitting, so nothing was shown.";
const NO_TITLE: &str = "Give the page a title.";
pub(super) const TOO_LONG: &str = "Packing the page took too long, so nothing was shown. Do not repeat the call with the same page.";

type Place = (ThreadId, u64);

struct Wait {
    caller: Caller,
    title: String,
    is_to_pin: bool,
    is_given_up: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Showing(BTreeMap<Place, Wait>);

impl Showing {
    pub fn forget(&mut self, thread: ThreadId) {
        self.0.retain(|(of, _), wait| {
            let is_other = *of != thread;
            if !is_other {
                wait.is_given_up.store(true, Ordering::Relaxed);
            }
            is_other
        });
    }
}

impl Desk {
    pub(super) fn called(&mut self, thread: ThreadId, call: u64, what: HarnessCall) {
        let caller = Caller {
            thread,
            call,
            run: self.run,
        };
        match what {
            HarnessCall::ShowPage(_) if self.leaving.is_some() => {
                self.answer_call(caller, Called::failed(LEAVES));
            }
            HarnessCall::ShowPage(page) => self.start_packing(caller, page),
            what => self.serve(caller, what),
        }
    }

    pub(super) fn answer_call(&self, caller: Caller, called: Called) {
        let Caller { thread, call, run } = caller;
        let connection = self.connection.as_ref().filter(|_| run == self.run);
        if let Some(connection) = connection {
            connection.send(Command::Called {
                thread,
                call,
                called,
            });
        }
    }

    fn start_packing(&mut self, caller: Caller, page: ShownPage) {
        let thread = caller.thread;
        let title = page.title.split_whitespace().collect::<Vec<_>>().join(" ");
        if title.is_empty() {
            self.answer_call(caller, Called::failed(NO_TITLE));
            return;
        }
        let Some(talk) = self.talk_mut(thread) else {
            return;
        };
        let key = talk.thread.reserve_page();
        let folder = talk.folder().clone();
        let file = PageFile { thread, entry: key };
        let (data, inbox) = (self.store.folder().to_path_buf(), self.inbox.clone());
        let is_given_up = Arc::new(AtomicBool::new(false));
        let given_up = is_given_up.clone();
        self.showing.0.insert(
            (thread, key),
            Wait {
                caller,
                title,
                is_to_pin: page.pin,
                is_given_up,
            },
        );
        self.timers.set(Purpose::GiveUpPage(thread, key), LONGEST);
        aside("harness-page", move || {
            let packed = pack(&page, &folder, &given_up).and_then(|packed| {
                pages::write(&data, file, packed.html.as_bytes())
                    .map_err(|e| format!("The page was not kept, so nothing was shown: {e}."))?;
                Ok(packed)
            });
            let note = Note::Packed {
                thread,
                key,
                packed,
            };
            if inbox.send(note).is_err() {
                let _ = pages::delete(&data, file);
            }
        });
    }

    pub(super) fn packed(&mut self, place: Place, packed: Result<Packed, String>) {
        let (thread, key) = place;
        self.timers.clear(Purpose::GiveUpPage(thread, key));
        let wait = self.showing.0.remove(&place);
        let (Some(talk), Some(wait)) = (self.talk_mut(thread), wait) else {
            let _ = pages::delete(self.store.folder(), PageFile { thread, entry: key });
            return;
        };
        let Wait {
            caller,
            title,
            is_to_pin,
            ..
        } = wait;
        let answer = packed.map(|packed| {
            let page = Page {
                title: title.clone(),
                height: FIRST_HEIGHT,
                source: packed.source,
            };
            talk.thread.show_page(key, page);
            let pinned = pin_shown(&mut talk.thread, key, &title, is_to_pin);
            if talk.thread.pins().has_unsaved() {
                talk.save();
            }
            shown(&title, pinned, &packed.left_out)
        });
        self.answer_call(caller, answer.into());
    }

    fn give_up(&mut self, place: Place, why: &str) {
        let (thread, key) = place;
        self.timers.clear(Purpose::GiveUpPage(thread, key));
        if let Some(wait) = self.showing.0.remove(&place) {
            wait.is_given_up.store(true, Ordering::Relaxed);
            self.answer_call(wait.caller, Called::failed(why));
        }
    }

    pub(super) fn took_too_long(&mut self, place: Place) {
        self.give_up(place, TOO_LONG);
    }

    pub(super) fn give_up_pages(&mut self, why: &str) {
        let places: Vec<Place> = self.showing.0.keys().copied().collect();
        for place in places {
            self.give_up(place, why);
        }
    }

    pub(super) fn give_up_pages_of(&mut self, thread: ThreadId) {
        let places = self.showing.0.keys().copied();
        let own: Vec<Place> = places.filter(|(of, _)| *of == thread).collect();
        for place in own {
            self.give_up(place, STOPPED);
        }
    }
}

fn shown(title: &str, pinned: &str, left_out: &[String]) -> String {
    let shown = format!("The page \u{201C}{title}\u{201D} is shown in your reply{pinned}.");
    if left_out.is_empty() {
        return shown;
    }
    let lines = left_out.iter().take(MOST_NAMED);
    let lines: String = lines.map(|line| format!("\n- {line}")).collect();
    let more = match left_out.len().saturating_sub(MOST_NAMED) {
        0 => String::new(),
        more => format!("\nand {more} more"),
    };
    format!("{shown} These parts are missing from it:{lines}{more}")
}
