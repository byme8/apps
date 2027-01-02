use ts_rs::{Config, TS};

use super::declared;
use crate::link::around::board::{
    Apparatus, AtBoard, Blocked, BoardAct, BoardCard, BoardColumn, BoardLabel,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        AtBoard,
        BoardAct,
        Blocked,
        Apparatus,
        BoardColumn,
        BoardLabel,
        BoardCard,
    ]
}
