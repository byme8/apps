use std::time::Instant;

use super::{CancelReason, HoldDetector, HoldEffect, Phase, Readiness};
use crate::input::hotkey::{Hotkey, HotkeyOwner, Key};
use crate::session::state::SessionState;
use crate::settings::Monitoring;

impl HoldDetector {
    pub(super) fn on_key_down(&mut self, key: Key, at: Instant, effects: &mut Vec<HoldEffect>) {
        if key == Key::ESCAPE {
            self.suppress();
            self.cancel(CancelReason::EscapePressed, effects);
            return;
        }

        let assigned = HotkeyOwner::ALL
            .into_iter()
            .any(|owner| self.assignments.get(owner).key == Some(key));
        if assigned {
            if self.phase != Phase::Idle {
                return;
            }
            let modifiers = self.modifiers;
            if let Some((owner, hotkey)) =
                self.matching(|h| h.key == Some(key) && h.modifiers == modifiers)
            {
                self.begin(owner, hotkey, at, effects);
            }
            return;
        }

        if self.is_holding() {
            self.suppress();
            self.cancel(CancelReason::ChordDuringHold, effects);
        }
    }

    pub(super) fn on_key_up(&mut self, key: Key, at: Instant, effects: &mut Vec<HoldEffect>) {
        if self.phase_hotkey().is_some_and(|h| h.key == Some(key)) {
            self.release_or_idle(at, effects);
        }
    }

    pub(super) fn release_or_idle(&mut self, at: Instant, effects: &mut Vec<HoldEffect>) {
        match self.phase {
            Phase::Holding {
                owner, pressed_at, ..
            } => self.release(owner, pressed_at, at, effects),
            _ => self.phase = Phase::Idle,
        }
    }

    pub(super) fn begin(
        &mut self,
        owner: HotkeyOwner,
        hotkey: Hotkey,
        pressed_at: Instant,
        effects: &mut Vec<HoldEffect>,
    ) {
        match owner {
            HotkeyOwner::MonitoringToggle => {
                if hotkey.is_pure_modifier() {
                    self.phase = Phase::Holding {
                        owner,
                        hotkey,
                        pressed_at,
                    };
                } else {
                    self.phase = Phase::Suppressed { hotkey };
                    effects.push(HoldEffect::ToggleMonitoring);
                }
            }
            HotkeyOwner::Profile(language) => {
                if self.monitoring != Monitoring::Active
                    || !(self.session.accepts_new_session() || self.session.is_transient_outcome())
                {
                    self.phase = Phase::Suppressed { hotkey };
                    return;
                }
                if let Readiness::Blocked(failure) = &self.readiness {
                    self.phase = Phase::Suppressed { hotkey };
                    effects.push(HoldEffect::ExplainNotReady(failure.clone()));
                    return;
                }
                self.phase = Phase::Holding {
                    owner,
                    hotkey,
                    pressed_at,
                };
                self.session = SessionState::Recording { language };
                effects.push(HoldEffect::HoldStarted {
                    language,
                    hotkey,
                    pressed_at,
                });
            }
        }
    }

    fn release(
        &mut self,
        owner: HotkeyOwner,
        pressed_at: Instant,
        at: Instant,
        effects: &mut Vec<HoldEffect>,
    ) {
        self.phase = Phase::Idle;
        match owner {
            HotkeyOwner::MonitoringToggle => effects.push(HoldEffect::ToggleMonitoring),
            HotkeyOwner::Profile(_) => {
                if let SessionState::Recording { language } = self.session {
                    self.session = SessionState::Transcribing { language };
                    effects.push(HoldEffect::HoldEnded {
                        held_for: at.saturating_duration_since(pressed_at),
                    });
                }
            }
        }
    }
}
