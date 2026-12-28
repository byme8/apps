use std::time::Duration;

use super::further::Further;
use super::{Outlet, Send};

pub enum Outlets {
    Main(Box<Outlet>),
    Further(Box<Further>),
}

impl Outlets {
    pub fn of_main(send: Send) -> Self {
        Self::Main(Box::new(Outlet::new(send)))
    }

    pub fn of_further(send: Send) -> Self {
        Self::Further(Box::new(Further::new(send)))
    }

    pub fn show_all_again(&mut self) {
        match self {
            Self::Main(outlet) => outlet.show_all_again(),
            Self::Further(outlet) => outlet.show_all_again(),
        }
    }

    pub fn flush(&mut self, number: u32) -> bool {
        match self {
            Self::Main(outlet) => outlet.flush(number),
            Self::Further(_) => false,
        }
    }

    pub fn body_due(&self) -> Option<Duration> {
        match self {
            Self::Main(outlet) => outlet.body_due(),
            Self::Further(_) => None,
        }
    }
}
