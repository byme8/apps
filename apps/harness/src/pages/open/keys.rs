use crate::pages::serve::Shelf;

const KEPT_KEYS: usize = 2;

pub struct Keys {
    pub shelf: Shelf,
    keys: Vec<String>,
}

impl Keys {
    pub fn on(shelf: Shelf) -> Self {
        Self {
            shelf,
            keys: Vec::new(),
        }
    }

    pub fn add(&mut self, key: String) {
        self.keys.push(key);
        while self.keys.len() > KEPT_KEYS {
            self.shelf.close(&self.keys.remove(0));
        }
    }

    pub fn close_all(&mut self) {
        for key in self.keys.drain(..) {
            self.shelf.close(&key);
        }
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        self.close_all();
    }
}
