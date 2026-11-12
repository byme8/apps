pub fn ease(elapsed: f64, duration: f64) -> f32 {
    egui::emath::easing::cubic_out((elapsed / duration).clamp(0.0, 1.0) as f32)
}

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub open: f64,
    pub close: f64,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            open: 0.20,
            close: 0.13,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Presence<K> {
    pub key: K,
    pub opened: f64,
    pub slides: bool,
    pub closed: Option<f64>,
}

impl<K> Presence<K> {
    pub fn live(&self) -> bool {
        self.closed.is_none()
    }

    pub fn opening(&self, now: f64, timing: &Timing) -> f32 {
        ease(now - self.opened, timing.open)
    }

    pub fn shown(&self, now: f64, timing: &Timing) -> f32 {
        let open = self.opening(now, timing);
        match self.closed {
            Some(at) => open * (1.0 - ease(now - at, timing.close)),
            None => open,
        }
    }

    pub fn moving(&self, now: f64, timing: &Timing) -> bool {
        self.closed.is_some() || now - self.opened < timing.open
    }
}

pub fn sync<K: Copy + PartialEq>(
    slots: &mut Vec<Presence<K>>,
    keys: &[K],
    now: f64,
    timing: &Timing,
    still_exists: impl Fn(K) -> bool,
) {
    for (i, &key) in keys.iter().enumerate() {
        let fresh = |slides| Presence {
            key,
            opened: now,
            slides,
            closed: None,
        };
        match slots.get_mut(i) {
            Some(slot) if slot.key == key && slot.live() => {}
            Some(slot) => *slot = fresh(!slot.live()),
            None => slots.push(fresh(i > 0)),
        }
    }
    for slot in slots.iter_mut().skip(keys.len()) {
        slot.closed.get_or_insert(now);
    }
    let mut index = 0;
    slots.retain(|slot| {
        let closing =
            slot.closed.is_some_and(|at| now - at < timing.close) && still_exists(slot.key);
        index += 1;
        index <= keys.len() || closing
    });
}
