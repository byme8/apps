use std::sync::OnceLock;

pub const VARIABLE: &str = "NOBS_FIXTURE";

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var(VARIABLE).is_ok_and(|value| value == "1"))
}
