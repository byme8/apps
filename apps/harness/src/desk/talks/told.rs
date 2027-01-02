use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::desk::Desk;
use crate::desk::talk::{Talk, Told};
use crate::desk::timers::Purpose;
use crate::list::model::first_line;
use crate::thread::ThreadId;
use crate::thread::message::Message;

const SAVE_TALK: Duration = Duration::from_secs(1);
const SAVE_UNSENT: Duration = Duration::from_millis(400);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

impl Desk {
    pub(in crate::desk) fn hear_touched(&mut self) {
        while let Some(thread) = self.touched.pop_first() {
            self.hear(thread);
        }
    }

    fn hear(&mut self, thread: ThreadId) {
        loop {
            let Some(talk) = self.talks.get_mut(&thread) else {
                return;
            };
            talk.announce();
            let told = std::mem::take(&mut talk.told);
            let only_saves = told.iter().all(|told| matches!(told, Told::SaveSoon));
            for told in told {
                self.heard(thread, told);
            }
            if only_saves {
                break;
            }
        }
        self.mark_changed(thread);
        self.tend(thread);
    }

    fn heard(&mut self, thread: ThreadId, told: Told) {
        match told {
            Told::Shown => self.send_dev_prompt(thread),
            Told::Woken => self.supply(thread),
            Told::Connect => self.reconnect(),
            Told::SaveSoon => self.timers.set_once(Purpose::SaveTalk(thread), SAVE_TALK),
            Told::UnsentChanged => {
                self.timers
                    .set_once(Purpose::SaveUnsent(thread), SAVE_UNSENT);
            }
            Told::ImagesLeft(images) => {
                self.save_now(thread);
                self.store.discard_images(&images);
            }
            Told::Offered => self.with_each_talk(|talk| talk.read_offers()),
            Told::HarnessCall { call, what } => self.called(thread, call, what),
            Told::Prompted(text) => {
                self.save_unsent(thread);
                self.write_down(thread, |record| {
                    record.started = true;
                    record.used = now();
                    if record.title.is_none() {
                        record.title = first_line(&text);
                    }
                });
            }
            Told::Stirred => self.stirred(thread),
            Told::TurnEnded => {
                self.turn_ended(thread);
                self.write_down(thread, |record| {
                    record.settled = true;
                    record.used = now();
                });
            }
            Told::Turned(course) => self.turned(thread, course),
            Told::Forks(message) => self.fork_asked(thread, message),
            Told::Started => self.start_waiting(thread),
            Told::PromptRemoved => self.prompt_removed(thread),
            Told::PromptEdited(is_open) => self.prompt_edited(thread, is_open),
            Told::Titled(title) => self.write_down(thread, |record| {
                if !record.has_given_title {
                    record.title = Some(title);
                }
            }),
            Told::Halted(halted) => self.write_down(thread, |record| record.halted = halted),
            Told::NotesSeen(seen) => self.write_down(thread, |record| record.notes_seen = seen),
            Told::Briefed(briefing) => {
                self.write_down(thread, |record| record.briefing = briefing);
            }
            Told::ModeDue(due) => self.write_down(thread, |record| record.mode_due = due),
            Told::SessionChanged(session) => self.write_down(thread, |record| {
                record.session = Some(session);
                record.settled = false;
            }),
            Told::OptionPicked { id, value } => self.write_down(thread, |record| {
                record.picked_mut().insert(id, value);
            }),
            Told::OptionsChanged(picked) => {
                self.write_down(thread, |record| *record.picked_mut() = picked);
            }
        }
    }

    fn send_dev_prompt(&mut self, thread: ThreadId) {
        if self.is_open(thread)
            && self.talks.get(&thread).is_some_and(Talk::takes_message)
            && let Some(prompt) = self.start.prompt.take()
        {
            self.with_thread(thread, |talk| {
                talk.submit(Message::plain(&prompt));
            });
        }
    }
}
