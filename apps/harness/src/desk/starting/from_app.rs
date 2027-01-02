use crate::desk::Desk;
use crate::desk::talk::Fate;
use crate::instance::{Activity, Listed, Reply};
use crate::list::model::{Mark, title_of};
use crate::thread::ThreadId;
use crate::thread::message::Message;

const GONE: &str = "the thread is not in Harness any more";
const BLANK: &str = "the message is empty";

fn activity(mark: Mark) -> Activity {
    match mark {
        Mark::None | Mark::Finished | Mark::Failed => Activity::Idle,
        Mark::Working => Activity::Working,
        Mark::Held | Mark::Asking | Mark::Waiting => Activity::Waiting,
    }
}

impl Desk {
    pub(super) fn threads_for_app(&self) -> Vec<Listed> {
        let threads = self.store.saved().threads.iter();
        threads
            .filter(|record| record.is_listed())
            .map(|record| Listed {
                id: record.id,
                title: title_of(record).to_string(),
                folder: record.folder.clone(),
                activity: activity(self.mark(record.id)),
                used: record.used,
            })
            .collect()
    }

    pub(super) fn message_from_app(&mut self, to: ThreadId, text: &str) -> Reply {
        if text.trim().is_empty() {
            return Reply::Refused(BLANK.to_string());
        }
        let target = self.store.thread(to);
        let target = target.filter(|record| record.started && !record.is_main);
        let Some(target) = target else {
            return Reply::Refused(GONE.to_string());
        };
        let fate = self.fate_in(target);
        self.store_message(to, Message::plain(text), fate);
        if fate == Fate::Waits {
            self.start_waiting(to);
        } else {
            self.go_on_in(to, fate);
        }
        match fate {
            Fate::Starts | Fate::Steered { .. } | Fate::Later | Fate::Waits => Reply::Done,
            Fate::Held | Fate::Halted | Fate::Failed | Fate::Unreadable | Fate::Unknown => {
                Reply::Waits
            }
        }
    }
}
