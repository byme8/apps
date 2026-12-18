use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::time::Instant;

use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use super::mask::AltMask;
use crate::input::{Key, KeyEvent, Modifier, Modifiers};
use crate::platform::KeySink;

const MODIFIER_KEYS: [(u32, Modifier); 8] = [
    (0xA0, Modifier::LeftShift),
    (0xA1, Modifier::RightShift),
    (0xA2, Modifier::LeftControl),
    (0xA3, Modifier::RightControl),
    (0xA4, Modifier::LeftOption),
    (0xA5, Modifier::RightOption),
    (0x5B, Modifier::LeftCommand),
    (0x5C, Modifier::RightCommand),
];

pub(super) struct HookState {
    pub(super) sink: KeySink,
    modifiers: Modifiers,
    mask: AltMask,
}

static STATE: Mutex<Option<HookState>> = Mutex::new(None);

fn modifier_of(vk: u32) -> Option<Modifier> {
    MODIFIER_KEYS
        .iter()
        .find(|(code, _)| *code == vk)
        .map(|(_, modifier)| *modifier)
}

pub(super) fn physical_modifiers() -> Modifiers {
    MODIFIER_KEYS
        .iter()
        // SAFETY: reads the asynchronous key state only.
        .filter(|(code, _)| unsafe { GetAsyncKeyState(*code as i32) } < 0)
        .fold(Modifiers::NONE, |set, (_, modifier)| set.with(*modifier))
}

pub(super) fn install(sink: Option<KeySink>) {
    let state = sink.map(|sink| HookState {
        sink,
        modifiers: physical_modifiers(),
        mask: AltMask::default(),
    });
    if let Ok(mut guard) = STATE.lock() {
        *guard = state;
    }
}

pub(super) fn with_state(f: impl FnOnce(&mut HookState)) {
    let Ok(mut guard) = STATE.lock() else { return };
    if let Some(state) = guard.as_mut() {
        let _ = catch_unwind(AssertUnwindSafe(|| f(state)));
    }
}

impl HookState {
    fn without_stale(&self, keep: Option<Modifier>) -> Modifiers {
        let held = physical_modifiers();
        self.modifiers
            .iter()
            .filter(|m| Some(*m) != keep && !held.contains(*m))
            .fold(self.modifiers, |set, m| set.without(m))
    }

    fn publish(&mut self, next: Modifiers, at: Instant) {
        if next != self.modifiers {
            self.modifiers = next;
            (self.sink)(KeyEvent::ModifiersChanged {
                modifiers: next,
                at,
            });
        }
    }

    pub(super) fn refresh(&mut self) {
        let next = self.without_stale(None);
        self.publish(next, Instant::now());
    }

    pub(super) fn key(&mut self, vk: u32, down: bool) {
        let at = Instant::now();
        let Some(modifier) = modifier_of(vk) else {
            self.mask.other_key();
            self.publish(self.without_stale(None), at);
            let key = Key(vk as u16);
            let modifiers = self.modifiers;
            (self.sink)(if down {
                KeyEvent::KeyDown { key, modifiers, at }
            } else {
                KeyEvent::KeyUp { key, modifiers, at }
            });
            return;
        };
        let next = self.without_stale(Some(modifier));
        if !down {
            self.mask.released(modifier, at);
        } else if !self.modifiers.contains(modifier) {
            self.mask.pressed(modifier, at);
        }
        let next = if down {
            next.with(modifier)
        } else {
            next.without(modifier)
        };
        self.publish(next, at);
    }
}
