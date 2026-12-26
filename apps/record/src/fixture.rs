use std::sync::OnceLock;

use crate::devices::Mic;

pub const VARIABLE: &str = "A_FIXTURE";
const CLOCK: f64 = 100.0;

pub fn requested() -> bool {
    static SET: OnceLock<bool> = OnceLock::new();
    *SET.get_or_init(|| cfg!(test) || std::env::var_os(VARIABLE).is_some_and(|v| v == "1"))
}

pub fn clock() -> Option<f64> {
    requested().then_some(CLOCK)
}

pub fn mics() -> Vec<Mic> {
    let mic = |id: &str, name: &str| Mic {
        id: id.to_owned(),
        name: name.to_owned(),
        enabled: true,
    };
    vec![
        mic("builtin", "Built-in Microphone"),
        mic("usb", "USB Audio Interface"),
    ]
}
