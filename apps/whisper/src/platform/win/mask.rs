use std::time::Instant;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY,
};

use crate::input::Modifier;
use crate::tuning::HOLD_ARMING_DELAY;

const UNASSIGNED_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

#[derive(Default)]
pub(super) struct AltMask {
    alt_since: Option<Instant>,
}

fn is_alt(modifier: Modifier) -> bool {
    matches!(modifier, Modifier::LeftOption | Modifier::RightOption)
}

impl AltMask {
    pub(super) fn pressed(&mut self, modifier: Modifier, at: Instant) {
        if is_alt(modifier) {
            self.alt_since = Some(at);
        }
    }

    pub(super) fn other_key(&mut self) {
        self.alt_since = None;
    }

    pub(super) fn released(&mut self, modifier: Modifier, at: Instant) {
        if !is_alt(modifier) {
            return;
        }
        let held_alone = self.alt_since.take();
        if held_alone.is_some_and(|since| at.duration_since(since) >= HOLD_ARMING_DELAY) {
            send_keys(&[(UNASSIGNED_KEY, true), (UNASSIGNED_KEY, false)]);
        }
    }
}

pub(super) fn send_keys(keys: &[(VIRTUAL_KEY, bool)]) -> u32 {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|(key, down)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: *key,
                    dwFlags: if *down {
                        KEYBD_EVENT_FLAGS(0)
                    } else {
                        KEYEVENTF_KEYUP
                    },
                    ..Default::default()
                },
            },
        })
        .collect();
    // SAFETY: `inputs` outlives the call and the size argument matches the element type.
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) }
}
