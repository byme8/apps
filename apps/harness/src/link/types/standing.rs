use ts_rs::{Config, TS};

use super::declared;
use crate::link::standing::{
    Ask, Composed, Given, Help, Offer, Offered, Phase, Piece, Question, Request, Standing, Trouble,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config, Standing, Phase, Trouble, Piece, Help, Request, Ask, Offered, Question, Offer,
        Composed, Given
    ]
}
