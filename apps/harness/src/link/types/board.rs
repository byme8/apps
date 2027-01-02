use ts_rs::{Config, TS};

use super::declared;
use crate::link::around::board::{
    Apparatus, AtBoard, Blocked, BoardAct, BoardBelow, BoardBy, BoardCard, BoardColumn, BoardGoing,
    BoardLabel, BoardLane, BoardLanes, BoardPlace, BoardStep, BoardWords, Leading,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        AtBoard,
        BoardPlace,
        BoardStep,
        BoardBy,
        BoardAct,
        Blocked,
        Apparatus,
        BoardColumn,
        BoardLabel,
        BoardBelow,
        BoardWords,
        BoardGoing,
        BoardCard,
        BoardLane,
        BoardLanes,
        Leading,
    ]
}
