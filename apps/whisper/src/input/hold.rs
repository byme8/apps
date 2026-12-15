use std::time::{Duration, Instant};

mod steps;

use crate::input::hotkey::{Hotkey, HotkeyAssignments, HotkeyOwner, KeyEvent, Modifiers};
use crate::language::Language;
use crate::session::state::{Failure, SessionState};
use crate::settings::Monitoring;
use crate::tuning;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readiness {
    Ready,
    Blocked(Failure),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelReason {
    EscapePressed,
    ChordDuringHold,
    ObservationSuspended,
    HotkeyReassigned,
}

impl CancelReason {
    pub fn message(self) -> &'static str {
        match self {
            CancelReason::EscapePressed => "Cancelled.",
            CancelReason::ChordDuringHold => "Cancelled — that was a keyboard shortcut.",
            CancelReason::ObservationSuspended => "Cancelled — monitoring was paused.",
            CancelReason::HotkeyReassigned => "Cancelled — the hotkey changed while it was held.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldEffect {
    HoldStarted {
        language: Language,
        hotkey: Hotkey,
        pressed_at: Instant,
    },
    HoldEnded {
        held_for: Duration,
    },
    Cancelled(CancelReason),
    ExplainNotReady(Failure),
    ToggleMonitoring,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldInput {
    Key(KeyEvent),
    ArmingElapsed { at: Instant },
    ObservationResumed { modifiers: Modifiers },
    ObservationSuspended,
    AssignmentsChanged(HotkeyAssignments),
    MonitoringChanged(Monitoring),
    SessionChanged(SessionState),
    ReadinessChanged(Readiness),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HoldOutcome {
    pub effects: Vec<HoldEffect>,
    pub arming_deadline: Option<Instant>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Arming {
        owner: HotkeyOwner,
        hotkey: Hotkey,
        pressed_at: Instant,
        deadline: Instant,
    },
    Holding {
        owner: HotkeyOwner,
        hotkey: Hotkey,
        pressed_at: Instant,
    },
    Suppressed {
        hotkey: Hotkey,
    },
}

#[derive(Clone, Debug)]
pub struct HoldDetector {
    assignments: HotkeyAssignments,
    monitoring: Monitoring,
    session: SessionState,
    readiness: Readiness,
    modifiers: Modifiers,
    phase: Phase,
}

impl HoldDetector {
    pub fn new(assignments: HotkeyAssignments, monitoring: Monitoring) -> Self {
        HoldDetector {
            assignments,
            monitoring,
            session: SessionState::resting(monitoring),
            readiness: Readiness::Ready,
            modifiers: Modifiers::NONE,
            phase: Phase::Idle,
        }
    }

    pub fn handle(&mut self, input: HoldInput) -> HoldOutcome {
        let mut effects = Vec::new();
        match input {
            HoldInput::Key(KeyEvent::ModifiersChanged { modifiers, at }) => {
                self.on_modifiers(modifiers, at, &mut effects)
            }
            HoldInput::Key(KeyEvent::KeyDown { key, modifiers, at }) => {
                self.modifiers = modifiers;
                self.on_key_down(key, at, &mut effects);
            }
            HoldInput::Key(KeyEvent::KeyUp { key, modifiers, at }) => {
                self.modifiers = modifiers;
                self.on_key_up(key, at, &mut effects);
            }
            HoldInput::Key(KeyEvent::PointerDown { .. }) => {
                if self.is_holding() && self.phase_hotkey().is_some_and(|h| h.is_pure_modifier()) {
                    self.suppress();
                    self.cancel(CancelReason::ChordDuringHold, &mut effects);
                }
            }
            HoldInput::ArmingElapsed { at } => {
                if let Phase::Arming {
                    owner,
                    hotkey,
                    pressed_at,
                    deadline,
                } = self.phase
                    && at >= deadline
                {
                    self.begin(owner, hotkey, pressed_at, &mut effects);
                }
            }
            HoldInput::ObservationResumed { modifiers } => {
                self.modifiers = modifiers;
                self.phase = Phase::Idle;
            }
            HoldInput::ObservationSuspended => {
                self.modifiers = Modifiers::NONE;
                self.phase = Phase::Idle;
                self.cancel(CancelReason::ObservationSuspended, &mut effects);
            }
            HoldInput::AssignmentsChanged(assignments) => {
                self.assignments = assignments;
                if let Some(owner) = self.phase_owner()
                    && Some(assignments.get(owner)) != self.phase_hotkey()
                {
                    self.suppress();
                    self.cancel(CancelReason::HotkeyReassigned, &mut effects);
                }
            }
            HoldInput::MonitoringChanged(monitoring) => {
                self.monitoring = monitoring;
                if self
                    .phase_owner()
                    .is_some_and(|owner| !self.is_armed(owner))
                {
                    self.suppress();
                    self.cancel(CancelReason::ObservationSuspended, &mut effects);
                }
            }
            HoldInput::SessionChanged(session) => self.session = session,
            HoldInput::ReadinessChanged(readiness) => self.readiness = readiness,
        }
        let arming_deadline = match self.phase {
            Phase::Arming { deadline, .. } => Some(deadline),
            _ => None,
        };
        HoldOutcome {
            effects,
            arming_deadline,
        }
    }

    fn phase_hotkey(&self) -> Option<Hotkey> {
        match self.phase {
            Phase::Idle => None,
            Phase::Arming { hotkey, .. }
            | Phase::Holding { hotkey, .. }
            | Phase::Suppressed { hotkey } => Some(hotkey),
        }
    }

    fn phase_owner(&self) -> Option<HotkeyOwner> {
        match self.phase {
            Phase::Arming { owner, .. } | Phase::Holding { owner, .. } => Some(owner),
            Phase::Idle | Phase::Suppressed { .. } => None,
        }
    }

    fn is_armed(&self, owner: HotkeyOwner) -> bool {
        match owner {
            HotkeyOwner::MonitoringToggle => true,
            HotkeyOwner::Profile(_) => self.monitoring == Monitoring::Active,
        }
    }

    fn suppress(&mut self) {
        if let Some(hotkey) = self.phase_hotkey() {
            self.phase = Phase::Suppressed { hotkey };
        }
    }

    fn cancel(&mut self, reason: CancelReason, effects: &mut Vec<HoldEffect>) {
        if self.session.is_cancellable() {
            self.session = SessionState::resting(self.monitoring);
            effects.push(HoldEffect::Cancelled(reason));
        }
    }

    fn matching(&self, predicate: impl Fn(&Hotkey) -> bool) -> Option<(HotkeyOwner, Hotkey)> {
        HotkeyOwner::ALL
            .into_iter()
            .map(|owner| (owner, self.assignments.get(owner)))
            .find(|(owner, hotkey)| predicate(hotkey) && self.is_armed(*owner))
    }

    fn on_modifiers(&mut self, updated: Modifiers, at: Instant, effects: &mut Vec<HoldEffect>) {
        let previous = self.modifiers;
        self.modifiers = updated;

        if let Some(hotkey) = self.phase_hotkey()
            && !updated.is_superset_of(hotkey.modifiers)
        {
            self.release_or_idle(at, effects);
        }

        if self.phase != Phase::Idle || !updated.is_strict_superset_of(previous) {
            return;
        }
        let Some((owner, hotkey)) =
            self.matching(|h| h.is_pure_modifier() && h.modifiers == updated)
        else {
            return;
        };
        self.phase = Phase::Arming {
            owner,
            hotkey,
            pressed_at: at,
            deadline: at + tuning::HOLD_ARMING_DELAY,
        };
    }

    pub fn is_holding(&self) -> bool {
        matches!(self.phase, Phase::Arming { .. } | Phase::Holding { .. })
    }
}
