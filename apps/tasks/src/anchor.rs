use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Pixels, canvas, prelude::*};

#[derive(Clone, Default)]
pub struct Anchor(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Anchor {
    pub fn get(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        let cell = self.0.clone();
        canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .size_full()
    }
}
