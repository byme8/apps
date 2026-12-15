use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, InteractiveElement, KeyDownEvent, Modifiers, MouseDownEvent, Window};

pub const DOUBLE_TAP_WINDOW: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapKey {
    Shift,
    Control,
    Alt,
    Platform,
}

impl TapKey {
    fn alone(self, m: &Modifiers) -> bool {
        let held = match self {
            TapKey::Shift => m.shift,
            TapKey::Control => m.control,
            TapKey::Alt => m.alt,
            TapKey::Platform => m.platform,
        };
        held && m.number_of_modifiers() == 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    FirstDown,
    FirstUp(Instant),
    SecondDown,
}

#[derive(Debug)]
pub struct DoubleTap {
    key: TapKey,
    window: Duration,
    phase: Phase,
}

impl DoubleTap {
    pub fn new(key: TapKey) -> Self {
        DoubleTap {
            key,
            window: DOUBLE_TAP_WINDOW,
            phase: Phase::Idle,
        }
    }

    pub fn modifiers(&mut self, m: &Modifiers, now: Instant) -> bool {
        let alone = self.key.alone(m);
        let none = m.number_of_modifiers() == 0;
        let (next, fired) = match self.phase {
            Phase::Idle | Phase::FirstUp(_) if !alone => (Phase::Idle, false),
            Phase::FirstUp(up) if now.duration_since(up) <= self.window => {
                (Phase::SecondDown, false)
            }
            Phase::Idle | Phase::FirstUp(_) => (Phase::FirstDown, false),
            Phase::FirstDown if alone => (Phase::FirstDown, false),
            Phase::FirstDown if none => (Phase::FirstUp(now), false),
            Phase::SecondDown if alone => (Phase::SecondDown, false),
            Phase::SecondDown if none => (Phase::Idle, true),
            Phase::FirstDown | Phase::SecondDown => (Phase::Idle, false),
        };
        self.phase = next;
        fired
    }

    pub fn interrupt(&mut self) {
        self.phase = Phase::Idle;
    }

    pub fn listen<E: InteractiveElement>(
        state: &Rc<RefCell<DoubleTap>>,
        element: E,
        on_tap: impl Fn(&mut Window, &mut App) + 'static,
    ) -> E {
        let (keys, mouse, mods) = (state.clone(), state.clone(), state.clone());
        element
            .capture_key_down(move |_: &KeyDownEvent, _, _| keys.borrow_mut().interrupt())
            .capture_any_mouse_down(move |_: &MouseDownEvent, _, _| mouse.borrow_mut().interrupt())
            .on_modifiers_changed(move |e, window, cx| {
                let fired = mods.borrow_mut().modifiers(&e.modifiers, Instant::now());
                if fired {
                    on_tap(window, cx);
                }
            })
    }
}
