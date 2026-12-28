use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct AreKept(Arc<(Mutex<Option<bool>>, Condvar)>);

impl AreKept {
    pub fn set(&self, are_kept: bool) {
        let (known, told) = &*self.0;
        known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(are_kept);
        told.notify_all();
    }

    pub fn wait(&self, longest: Duration) -> bool {
        let (known, told) = &*self.0;
        let known = known.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = told.wait_timeout_while(known, longest, |known| known.is_none());
        let (known, _) = waited.unwrap_or_else(PoisonError::into_inner);
        *known == Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(20);
    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn without_an_answer_the_wait_ends_and_nothing_is_kept() {
        let are_kept = AreKept::default();
        assert!(!are_kept.wait(SHORT));
        are_kept.set(true);
        assert!(are_kept.wait(SHORT));
    }

    #[test]
    fn a_wait_ends_with_the_first_answer() {
        let are_kept = AreKept::default();
        let later = are_kept.clone();
        let waiting = std::thread::spawn(move || later.wait(LONG));
        are_kept.set(false);
        are_kept.set(true);
        assert!(!waiting.join().expect("an answer"));
        assert!(!are_kept.wait(SHORT));
    }
}
