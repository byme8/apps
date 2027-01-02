use ts_rs::{Config, TS};

use super::declared;
use crate::link::beside::devices::{
    DeviceAnswer, DeviceQuestion, Devices, DevicesAct, PairedDevice, PairingCode,
};
use crate::link::beside::settings::{ModeChoice, ModeRow, Program, Settings, SettingsAct, Theme};
use crate::link::beside::terminal::{TerminalAct, TerminalPanel};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        TerminalAct,
        TerminalPanel,
        DevicesAct,
        DeviceAnswer,
        DeviceQuestion,
        PairingCode,
        PairedDevice,
        Devices,
        SettingsAct,
        Theme,
        Program,
        ModeChoice,
        ModeRow,
        Settings
    ]
}
