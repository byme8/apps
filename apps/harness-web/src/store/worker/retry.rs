use std::time::{Duration, Instant};

const SHORTEST: Duration = Duration::from_secs(5);
const LONGEST: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Retry {
    wait: Option<Duration>,
    at: Option<Instant>,
}

impl Retry {
    pub fn failed(&mut self) {
        let wait = self.wait.map_or(SHORTEST, |wait| (wait * 2).min(LONGEST));
        self.wait = Some(wait);
        self.at = Some(Instant::now() + wait);
    }

    pub fn worked(&mut self) {
        *self = Self::default();
    }

    pub fn left(&self) -> Option<Duration> {
        let left = self.at?.saturating_duration_since(Instant::now());
        (!left.is_zero()).then_some(left)
    }

    pub fn is_waiting(&self) -> bool {
        self.left().is_some()
    }
}
