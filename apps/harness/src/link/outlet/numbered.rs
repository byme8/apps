use super::Send;
use crate::link::change::{Batch, Change};

pub struct Numbered {
    send: Send,
    number: u32,
    is_next_whole: bool,
}

impl Numbered {
    pub fn new(send: Send) -> Self {
        Self {
            send,
            number: 0,
            is_next_whole: true,
        }
    }

    pub fn show_all_again(&mut self) {
        self.is_next_whole = true;
    }

    pub fn takes_whole(&mut self) -> bool {
        std::mem::take(&mut self.is_next_whole)
    }

    pub fn batch(&mut self, whole: bool, changes: Vec<Change>) -> bool {
        self.number += 1;
        let arrived = (self.send)(Batch {
            number: self.number,
            whole,
            changes,
        });
        self.is_next_whole |= !arrived;
        arrived
    }
}
