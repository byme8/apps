use ts_rs::{Config, TS};

use super::declared;
use crate::harness::Icon;
use crate::limits::{LimitWindow, LimitsProblem, WindowKind};
use crate::link::limits::{AgentLimits, AllLimits, LimitsReading, ServerNow};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        WindowKind,
        LimitWindow,
        LimitsProblem,
        LimitsReading,
        Icon,
        AgentLimits,
        ServerNow,
        AllLimits
    ]
}
