use std::time::Duration;

use crate::desk::asking::DialogKind;
use crate::desk::timers::Purpose;
use crate::desk::{Desk, Note, Question, QuitBy, WindowName};
use crate::link::threads::{Dialog, Listed};

const LONGEST_SILENCE: Duration = Duration::from_secs(2);
const LONGEST_ANSWER: Duration = Duration::from_secs(5);
const MOST_LISTED: usize = 8;

pub enum Asked {
    InWindow { silent: Option<u32>, is_drawn: bool },
    Natively { number: u32 },
}

fn lines(listed: &[Listed]) -> impl Iterator<Item = String> {
    let left = listed.len().saturating_sub(MOST_LISTED);
    let shown = listed.iter().take(MOST_LISTED);
    let shown = shown.map(|Listed { title, folder, .. }| match folder.as_str() {
        "" => title.clone(),
        folder => format!("{title} — {folder}"),
    });
    shown.chain((left > 0).then(|| format!("and {left} more")))
}

fn question(dialog: Dialog) -> Option<Question> {
    let Dialog::Confirm {
        title,
        sentences,
        listed,
        confirm,
        ..
    } = dialog
    else {
        return None;
    };
    let text: Vec<String> = sentences.into_iter().chain(lines(&listed)).collect();
    Some(Question {
        title,
        text: text.join("\n"),
        confirm,
    })
}

impl Desk {
    pub(super) fn ask_in_window(&mut self) {
        self.show();
        let number = self.count();
        let window = self.window_mut(WindowName::Main);
        if let Some(outlet) = window.and_then(|window| window.outlet.as_mut()) {
            outlet.flush(number);
        }
        let silent = Some(number);
        if let Some(quitting) = &mut self.quitting {
            let is_drawn = matches!(quitting.asked, Some(Asked::InWindow { is_drawn: true, .. }));
            quitting.asked = Some(Asked::InWindow { silent, is_drawn });
            self.timers.set(Purpose::QuitQuestion, LONGEST_SILENCE);
        }
    }

    pub(in crate::desk) fn ask_again_in_window(&mut self) {
        let asked = self.quitting.as_mut().and_then(|q| q.asked.as_mut());
        if let Some(Asked::InWindow { is_drawn, .. }) = asked {
            *is_drawn = false;
            self.ask_in_window();
        }
    }

    pub(in crate::desk) fn window_answers(&mut self, number: u32) {
        let asked = self.quitting.as_mut().and_then(|q| q.asked.as_mut());
        if let Some(Asked::InWindow { silent, .. }) = asked
            && *silent == Some(number)
        {
            *silent = None;
        }
    }

    pub(in crate::desk) fn dialog_drawn(&mut self, name: WindowName, number: u32) {
        let dialog = self.window(name).and_then(|window| window.dialog.as_ref());
        let is_it = dialog.is_some_and(|asking| {
            asking.number == number && matches!(asking.what, DialogKind::Quit)
        });
        let asked = self.quitting.as_mut().and_then(|q| q.asked.as_mut());
        if let Some(Asked::InWindow { is_drawn, .. }) = asked.filter(|_| is_it) {
            *is_drawn = true;
        }
    }

    pub(in crate::desk) fn look_at_quit_question(&mut self) {
        match self.quitting.as_ref().and_then(|q| q.asked.as_ref()) {
            Some(Asked::InWindow {
                silent: None,
                is_drawn: true,
            }) => self.ask_in_window(),
            Some(Asked::InWindow { .. }) => self.ask_natively(),
            Some(Asked::Natively { .. }) => {
                self.host.stop_asking();
                self.stop_and_quit();
            }
            None => {}
        }
    }

    fn ask_natively(&mut self) {
        let window = self.window_mut(WindowName::Main);
        let asking = window.and_then(|window| window.dialog.take());
        let Some(question) = asking.and_then(|asking| question(asking.dialog)) else {
            self.refuse_quit();
            return;
        };
        let number = self.count();
        if let Some(quitting) = &mut self.quitting {
            quitting.asked = Some(Asked::Natively { number });
        }
        let inbox = self.inbox.clone();
        let then = move |may_quit| {
            let asked = number;
            let _ = inbox.send(Note::QuitAnswered { asked, may_quit });
        };
        self.host.ask(question, Box::new(then));
        self.limit_native_question();
    }

    pub(super) fn limit_native_question(&mut self) {
        let quitting = self.quitting.as_ref();
        let is_limited = quitting.is_some_and(|quitting| {
            quitting.by == QuitBy::System && matches!(quitting.asked, Some(Asked::Natively { .. }))
        });
        if is_limited {
            self.timers.set_once(Purpose::QuitQuestion, LONGEST_ANSWER);
        }
    }

    pub(in crate::desk) fn quit_answered(&mut self, number: u32, may_quit: bool) {
        let asked = self.quitting.as_ref().and_then(|q| q.asked.as_ref());
        match asked {
            Some(Asked::Natively { number: asked }) if *asked == number => {}
            _ => return,
        }
        if may_quit {
            self.stop_and_quit();
        } else {
            self.refuse_quit();
        }
    }
}
