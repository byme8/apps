use std::time::{Duration, Instant};

use super::launch::TS_MISSING;

const FIRST_WAIT: Duration = Duration::from_secs(10);
const LONGEST_WAIT: Duration = Duration::from_secs(120);

pub fn crash_is_permanent(message: &str) -> bool {
    message == TS_MISSING
}

#[derive(Default)]
pub struct Backoff {
    until: Option<Instant>,
    next_wait: Option<Duration>,
    permanent: bool,
}

impl Backoff {
    pub fn crashed(&mut self, message: &str, now: Instant) {
        if crash_is_permanent(message) {
            self.permanent = true;
            return;
        }
        let wait = self.next_wait.unwrap_or(FIRST_WAIT);
        self.until = Some(now + wait);
        self.next_wait = Some((wait * 2).min(LONGEST_WAIT));
    }

    pub fn blocks(&self, now: Instant) -> bool {
        self.permanent || self.until.is_some_and(|at| now < at)
    }

    pub fn reset(&mut self) {
        *self = Backoff::default();
    }
}
