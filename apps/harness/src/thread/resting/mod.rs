use std::time::{Duration, SystemTime};

use super::message::{Message, Outgoing};
use super::state::{Problem, State};
use super::steering::InFlight;
use super::{Outcome, Thread};

const COMPACT: &str = "compact";
const WHY: &str = "Harness compacts the context while the agent still has it in its cache.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rest {
    #[default]
    None,
    Since(SystemTime),
    Compacting,
}

fn starts_after(lifetime: Duration) -> Duration {
    lifetime * 11 / 12
}

fn too_late_after(lifetime: Duration) -> Duration {
    lifetime * 29 / 30
}

impl Thread {
    pub fn is_compacting_at_rest(&self) -> bool {
        self.rest == Rest::Compacting
    }

    pub fn rests_since(&mut self, now: SystemTime) {
        self.rest = Rest::Since(now);
    }

    fn cache_lifetime(&self) -> Option<Duration> {
        self.usage?.cache_seconds.map(Duration::from_secs)
    }

    fn is_full_enough(&self) -> bool {
        let usage = self.usage.as_ref();
        usage.is_some_and(|usage| usage.compacts_at.is_some_and(|at| usage.used * 4 >= at * 3))
    }

    fn owes_nothing(&self) -> bool {
        self.symbols_notice().is_none() && self.fork_notice().is_none() && !self.is_context_due()
    }

    pub fn compaction_due(&self) -> Option<SystemTime> {
        let Rest::Since(since) = self.rest else {
            return None;
        };
        let lifetime = self.cache_lifetime()?;
        let is_free = self.takes_message() && self.can_send() && !self.is_busy();
        let is_waiting = self.has_requests() || self.queue.has_ready();
        let can_compact = self.commands().iter().any(|known| known.name == COMPACT);
        let is_worth_it = self.is_full_enough() && can_compact && self.owes_nothing();
        (is_free && !is_waiting && is_worth_it).then(|| since + starts_after(lifetime))
    }

    pub fn compact_at_rest(&mut self, now: SystemTime) -> Option<Outgoing> {
        self.compaction_due()?;
        let Rest::Since(since) = std::mem::take(&mut self.rest) else {
            return None;
        };
        let rested = now.duration_since(since).ok()?;
        if rested >= too_late_after(self.cache_lifetime()?) {
            return None;
        }
        self.transcript.note(WHY);
        let outgoing = self.outgoing(Message::plain(&format!("/{COMPACT}")));
        self.sent = Some(InFlight::new(outgoing.clone(), false));
        self.start_turn(&outgoing.uuid);
        self.rest = Rest::Compacting;
        Some(outgoing)
    }

    pub fn compacted_at_rest(&mut self, mut outcomes: Vec<Outcome>) -> Vec<Outcome> {
        outcomes.retain(|outcome| {
            let is_own = matches!(
                outcome,
                Outcome::TurnEnded | Outcome::GiveBack(_) | Outcome::GiveBackTaken(_)
            );
            !is_own
        });
        if self.in_turn() {
            return outcomes;
        }
        self.rest = Rest::None;
        if self.connected()
            && let State::Failed(Problem::Agent(failure)) = &self.state
        {
            let note = format!("The context was not compacted: {}", failure.message);
            self.transcript.note(note);
            self.state.go_on();
        }
        outcomes
    }
}
