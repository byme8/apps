use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    steady: Instant,
    wall: SystemTime,
}

impl Moment {
    pub fn now() -> Self {
        Self {
            steady: Instant::now(),
            wall: SystemTime::now(),
        }
    }

    pub fn of(steady: Instant, wall: SystemTime) -> Self {
        Self { steady, wall }
    }

    pub(super) fn is_within(&self, life: Duration, start: &Self) -> bool {
        let steady = self.steady.saturating_duration_since(start.steady);
        let wall = self.wall.duration_since(start.wall);
        steady < life && wall.is_ok_and(|wall| wall < life)
    }
}
