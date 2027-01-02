use ts_rs::{Config, TS};

use super::declared;
use crate::link::around::board::{
    Apparatus, AtBoard, Blocked, BoardAct, BoardBelow, BoardCard, BoardColumn, BoardGoing,
    BoardLabel, BoardPlace, BoardWords,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        AtBoard,
        BoardPlace,
        BoardAct,
        Blocked,
        Apparatus,
        BoardColumn,
        BoardLabel,
        BoardBelow,
        BoardWords,
        BoardGoing,
        BoardCard,
    ]
}
