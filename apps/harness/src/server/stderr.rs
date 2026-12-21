use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

const LIMIT: usize = 64 * 1024;

#[derive(Clone, Default)]
pub struct StderrTail(Arc<Mutex<VecDeque<u8>>>);

impl StderrTail {
    pub fn push(&self, said: &[u8]) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.extend(said);
        let excess = kept.len().saturating_sub(LIMIT);
        kept.drain(..excess);
    }

    pub fn text(&self) -> String {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(kept.make_contiguous())
            .trim()
            .to_string()
    }
}
