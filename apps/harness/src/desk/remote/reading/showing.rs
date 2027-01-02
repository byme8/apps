use std::time::{Duration, Instant};

use super::not_shown;
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;

const BETWEEN_SENDS: Duration = Duration::from_millis(50);
const BETWEEN_LOOKS: Duration = Duration::from_millis(250);

impl Desk {
    pub(in crate::desk) fn show_guests(&mut self) {
        self.close_unlisted();
        let reading = self.remote.guests.reading();
        if !reading.is_empty() {
            let since = self.remote.shown_at.map(|at| at.elapsed());
            match since.and_then(|since| BETWEEN_SENDS.checked_sub(since)) {
                Some(rest) if !rest.is_zero() => self.timers.set_once(Purpose::Guests, rest),
                _ => self.draw_for(reading.into_iter().map(|(link, _)| link).collect()),
            }
        }
        self.settle_left();
    }

    fn close_unlisted(&mut self) {
        for (link, thread) in self.remote.guests.reading() {
            if !self.may_show(thread) {
                self.remote.guests.close(link);
                self.send_to(link, &not_shown(thread));
            }
        }
    }

    fn draw_for(&mut self, links: Vec<u64>) {
        self.timers.clear(Purpose::Guests);
        self.remote.shown_at = Some(Instant::now());
        for link in links {
            if self.is_behind(link) {
                self.timers.set_once(Purpose::Guests, BETWEEN_LOOKS);
                continue;
            }
            let Some(viewed) = self.remote.guests.viewed_mut(link) else {
                continue;
            };
            let Some(talk) = self.talks.get_mut(&viewed.thread) else {
                continue;
            };
            talk.draw();
            if let Some(news) = viewed.news(talk) {
                self.send_to(link, &news);
            }
        }
    }

    pub(super) fn is_behind(&mut self, link: u64) -> bool {
        let host = self.remote.host.as_ref();
        let waiting = host.map_or(0, |host| host.waiting(link));
        self.remote.guests.is_behind(link, waiting)
    }

    fn settle_left(&mut self) {
        let talks = &self.talks;
        let is_over = |talk: &Talk| talk.is_read() || talk.unreadable().is_some();
        let left = self
            .remote
            .guests
            .take_left(|thread| talks.get(&thread).is_none_or(is_over));
        for thread in &left {
            self.tend(*thread);
        }
        if !left.is_empty() {
            self.drop_closed();
        }
    }
}
