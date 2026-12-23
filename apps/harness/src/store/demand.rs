use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[derive(Default)]
pub struct Demand {
    is_leaving: AtomicBool,
    waiting: AtomicUsize,
}

impl Demand {
    pub fn asked(&self) {
        self.waiting.fetch_add(1, Ordering::AcqRel);
    }

    pub fn taken(&self) {
        self.waiting.fetch_sub(1, Ordering::AcqRel);
    }

    pub fn leave(&self) {
        self.is_leaving.store(true, Ordering::Release);
    }

    pub fn is_leaving(&self) -> bool {
        self.is_leaving.load(Ordering::Acquire)
    }

    pub fn is_pressing(&self) -> bool {
        self.is_leaving() || self.waiting.load(Ordering::Acquire) > 0
    }
}
