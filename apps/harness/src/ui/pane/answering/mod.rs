use std::time::Duration;

use gpui::Context;

use super::Pane;
use crate::server::command::Command;
use crate::server::event::LookUp;
use crate::thread::context::look::{self, AT_ONCE, Search};
use crate::thread::context::told::told;

const TURN_OF_THE_WINDOW: Duration = Duration::from_millis(1);

impl Pane {
    pub(super) fn look_up(&mut self, lookup: u64, what: LookUp, cx: &mut Context<Self>) {
        match what {
            LookUp::Search { words } => self.search(lookup, &words, cx),
            LookUp::Read {
                position,
                count,
                from,
            } => {
                let transcript = self.thread.transcript();
                let text = look::read(transcript, position, count, from, self.thread.names());
                self.found(lookup, text);
            }
        }
    }

    pub fn told(&self, position: Option<u64>, count: usize, from: usize) -> Option<String> {
        let thread = &self.thread;
        let tell = || told(thread.transcript(), position, count, from, thread.names());
        self.copy.is_shown().then(tell)
    }

    fn search(&self, lookup: u64, words: &str, cx: &mut Context<Self>) {
        let names = self.thread.names().clone();
        let mut search = Search::new(words, names, self.thread.asked_at());
        cx.spawn(async move |pane, cx| {
            loop {
                let goes_on = pane.update(cx, |pane, _| {
                    search.go_on(pane.thread.transcript(), AT_ONCE)
                });
                match goes_on {
                    Ok(true) => cx.background_executor().timer(TURN_OF_THE_WINDOW).await,
                    Ok(false) => break,
                    Err(_) => return,
                }
            }
            let _ = pane.update(cx, |pane, _| pane.found(lookup, search.answer()));
        })
        .detach();
    }

    fn found(&self, lookup: u64, text: String) {
        self.command(Command::Found {
            thread: self.thread.id,
            lookup,
            text,
        });
    }
}
