use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{App, Context, Task};

use super::Shell;
use crate::thread::ThreadId;
use crate::thread::state::State;

const IDLE_SECONDS: &str = "HARNESS_IDLE_SECONDS";
const HALF_AN_HOUR: Duration = Duration::from_secs(30 * 60);

pub struct IdleClock {
    limit: Duration,
    since: HashMap<ThreadId, Instant>,
    timer: Option<Task<()>>,
}

impl Default for IdleClock {
    fn default() -> Self {
        let chosen = std::env::var(IDLE_SECONDS).ok();
        let seconds = chosen.and_then(|seconds| seconds.trim().parse().ok());
        Self::with_limit(seconds.map_or(HALF_AN_HOUR, Duration::from_secs))
    }
}

impl IdleClock {
    pub fn with_limit(limit: Duration) -> Self {
        Self {
            limit,
            since: HashMap::new(),
            timer: None,
        }
    }
}

impl Shell {
    #[cfg(test)]
    pub fn close_idle_after(&mut self, limit: Duration) {
        self.idle = IdleClock::with_limit(limit);
    }

    fn is_idle(&self, thread: ThreadId, cx: &App) -> bool {
        let is_shown = self.bar.read(cx).tabs().find(thread).is_some();
        let pane = self.panes.get(&thread);
        !is_shown
            && pane.is_some_and(|pane| {
                let thread = pane.read(cx).thread();
                *thread.state() == State::Idle && !thread.is_busy()
            })
    }

    pub(super) fn tend(&mut self, thread: ThreadId, anew: bool, cx: &mut Context<Self>) {
        let was_idle = self.idle.since.contains_key(&thread);
        let is_idle = self.is_idle(thread, cx);
        if !is_idle {
            self.idle.since.remove(&thread);
        } else if anew || !was_idle {
            self.idle.since.insert(thread, Instant::now());
        }
        if is_idle != was_idle {
            self.wait_for_idle(cx);
        }
    }

    pub(super) fn tend_all(&mut self, cx: &mut Context<Self>) {
        let known: Vec<ThreadId> = self
            .panes
            .keys()
            .chain(self.idle.since.keys())
            .copied()
            .collect();
        for thread in known {
            self.tend(thread, false, cx);
        }
    }

    fn wait_for_idle(&mut self, cx: &mut Context<Self>) {
        let Some(first) = self.idle.since.values().min() else {
            self.idle.timer = None;
            return;
        };
        let left = self.idle.limit.saturating_sub(first.elapsed());
        self.idle.timer = Some(cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(left).await;
            let _ = shell.update(cx, |shell, cx| shell.close_idle(cx));
        }));
    }

    fn close_idle(&mut self, cx: &mut Context<Self>) {
        let limit = self.idle.limit;
        let due: Vec<ThreadId> = self
            .idle
            .since
            .iter()
            .filter(|(_, since)| since.elapsed() >= limit)
            .map(|(thread, _)| *thread)
            .collect();
        for thread in due {
            self.idle.since.remove(&thread);
            if let Some(pane) = self.panes.get(&thread) {
                pane.update(cx, |pane, cx| pane.close(cx));
            }
        }
        self.drop_closed(cx);
        self.wait_for_idle(cx);
        self.refresh(cx);
    }
}
