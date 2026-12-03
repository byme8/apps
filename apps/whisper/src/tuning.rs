use std::time::Duration;

pub const MIN_RECORDING: Duration = Duration::from_millis(300);
pub const MAX_RECORDING: Duration = Duration::from_secs(180);
pub const CLIPBOARD_RESTORE_DELAY: Duration = Duration::from_millis(150);
pub const HOLD_ARMING_DELAY: Duration = Duration::from_millis(120);
pub const SAMPLE_RATE: u32 = 16_000;
