use objc2_core_graphics::CGEventFlags;

use crate::input::{Modifier, Modifiers};

const DEVICE_FLAGS: [(u64, Modifier); 8] = [
    (0x0000_0001, Modifier::LeftControl),
    (0x0000_2000, Modifier::RightControl),
    (0x0000_0002, Modifier::LeftShift),
    (0x0000_0004, Modifier::RightShift),
    (0x0000_0008, Modifier::LeftCommand),
    (0x0000_0010, Modifier::RightCommand),
    (0x0000_0020, Modifier::LeftOption),
    (0x0000_0040, Modifier::RightOption),
];

const GENERIC_FLAGS: [(CGEventFlags, Modifier, Modifier); 4] = [
    (
        CGEventFlags::MaskControl,
        Modifier::LeftControl,
        Modifier::RightControl,
    ),
    (
        CGEventFlags::MaskShift,
        Modifier::LeftShift,
        Modifier::RightShift,
    ),
    (
        CGEventFlags::MaskCommand,
        Modifier::LeftCommand,
        Modifier::RightCommand,
    ),
    (
        CGEventFlags::MaskAlternate,
        Modifier::LeftOption,
        Modifier::RightOption,
    ),
];

pub(super) fn modifiers_from(flags: CGEventFlags) -> Modifiers {
    let raw = flags.0;
    let mut set = DEVICE_FLAGS
        .iter()
        .filter(|(bit, _)| raw & bit != 0)
        .fold(Modifiers::NONE, |set, (_, modifier)| set.with(*modifier));
    for (generic, left, right) in GENERIC_FLAGS {
        if flags.contains(generic) && !set.contains(left) && !set.contains(right) {
            set = set.with(left);
        }
    }
    if flags.contains(CGEventFlags::MaskSecondaryFn) {
        set = set.with(Modifier::Function);
    }
    set
}
