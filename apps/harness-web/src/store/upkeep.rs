use std::time::{Duration, Instant};

use super::conversation::writes::Tally;

const MB: u64 = 1024 * 1024;
const FORGET_BYTES: u64 = 32 * MB;
const FORGET_RECORDS: u64 = 5_000;
const MEASURE_BYTES: u64 = 32 * MB;
const LARGEST_MEASURED: u64 = 512 * MB;
const LEAST_FREE: u64 = 32 * MB;
const SHORTEST_QUIET: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });
const LONGEST_QUIET: Duration = Duration::from_secs(600);
const FIRST_STRIDE: u64 = 64;
const LONGEST_STRIDE: u64 = 1024;
const LONG_CALL: Duration = Duration::from_millis(100);

pub enum Next {
    Nothing,
    Wait(Duration),
    Forget,
    Measure,
    Shrink,
}

pub struct Upkeep {
    unforgotten: Tally,
    unmeasured: u64,
    still_since: Instant,
    quiet: Duration,
    stride: u64,
    is_forgetting: bool,
    may_measure: bool,
    is_half_free: bool,
    holds_removed: bool,
}

impl Default for Upkeep {
    fn default() -> Self {
        Self {
            unforgotten: Tally::default(),
            unmeasured: 0,
            still_since: Instant::now(),
            quiet: SHORTEST_QUIET,
            stride: FIRST_STRIDE,
            is_forgetting: false,
            may_measure: true,
            is_half_free: false,
            holds_removed: false,
        }
    }
}

impl Upkeep {
    pub fn next(&self, is_erasing: bool) -> Next {
        if self.must_forget() {
            return Next::Forget;
        }
        let must_shrink = self.is_half_free || self.holds_removed && !is_erasing;
        if !must_shrink && !self.may_measure {
            return Next::Nothing;
        }
        let left = self.quiet.saturating_sub(self.still_since.elapsed());
        if !left.is_zero() {
            Next::Wait(left)
        } else if !must_shrink {
            Next::Measure
        } else if self.unforgotten.records > 0 {
            Next::Forget
        } else {
            Next::Shrink
        }
    }

    pub fn must_forget(&self) -> bool {
        self.is_forgetting
            || self.unforgotten.bytes >= FORGET_BYTES
            || self.unforgotten.records >= FORGET_RECORDS
    }

    pub fn forget_soon(&mut self) {
        self.is_forgetting = true;
    }

    pub fn stride(&self) -> u64 {
        self.stride
    }

    pub fn forgot(&mut self, took: Duration, is_all: bool) {
        if took > LONG_CALL {
            self.stride = (self.stride / 2).max(1);
        } else if took < LONG_CALL / 4 {
            self.stride = (self.stride * 2).min(LONGEST_STRIDE);
        }
        if is_all {
            self.is_forgetting = false;
            self.unforgotten = Tally::default();
        }
    }

    pub fn wrote(&mut self, written: Tally) {
        self.unforgotten += written;
        self.unmeasured += written.bytes;
        self.may_measure |= self.unmeasured >= MEASURE_BYTES;
    }

    pub fn is_used(&mut self) {
        self.still_since = Instant::now();
    }

    pub fn is_measurable(length: u64) -> bool {
        length <= LARGEST_MEASURED
    }

    pub fn measured(&mut self, free: u64, length: u64) {
        self.may_measure = false;
        self.unmeasured = 0;
        self.is_half_free = free >= LEAST_FREE && free > length / 2;
    }

    pub fn holds_removed(&self) -> bool {
        self.holds_removed
    }

    pub fn removed(&mut self) {
        self.holds_removed = true;
    }

    pub fn shrank(&mut self) {
        self.holds_removed = false;
        self.quiet = SHORTEST_QUIET;
        self.measured(0, 0);
    }

    pub fn put_off(&mut self) {
        self.quiet = (self.quiet * 2).min(LONGEST_QUIET);
        self.still_since = Instant::now();
    }
}
