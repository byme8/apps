use flume::Sender;

use crate::desk::aside;

const COUNT: usize = 4;

type Work = Box<dyn FnOnce() + Send>;

pub struct Helpers(Sender<Work>);

impl Helpers {
    pub fn start(name: &str) -> Self {
        let (give, given) = flume::unbounded::<Work>();
        for _ in 0..COUNT {
            let given = given.clone();
            aside(name, move || {
                for work in given {
                    work();
                }
            });
        }
        Self(give)
    }

    pub fn give(&self, work: impl FnOnce() + Send + 'static) {
        let _ = self.0.send(Box::new(work));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    #[test]
    fn many_requests_are_all_answered_by_a_few_threads() {
        let helpers = Helpers::start("harness-test");
        let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (done, all) = flume::unbounded();
        for _ in 0..200 {
            let (now, most, done) = (now.clone(), most.clone(), done.clone());
            helpers.give(move || {
                most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(1));
                now.fetch_sub(1, Ordering::SeqCst);
                let _ = done.send(());
            });
        }
        drop(done);
        assert_eq!(all.iter().count(), 200);
        assert!(most.load(Ordering::SeqCst) <= COUNT);
    }
}
