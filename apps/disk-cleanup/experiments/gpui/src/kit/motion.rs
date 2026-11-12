pub fn ease(elapsed: f64, duration: f64) -> f32 {
    let t = (elapsed / duration).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - t).powi(3)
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

#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f64,
    to: f64,
    started: f64,
    duration: f64,
}

impl Tween {
    pub fn new(value: f64, duration: f64) -> Self {
        Self {
            from: value,
            to: value,
            started: f64::NEG_INFINITY,
            duration,
        }
    }

    pub fn value(&self, now: f64) -> f64 {
        if self.moving(now) {
            self.from + (self.to - self.from) * f64::from(ease(now - self.started, self.duration))
        } else {
            self.to
        }
    }

    pub fn set(&mut self, to: f64, now: f64) {
        if to != self.to {
            self.from = self.value(now);
            self.to = to;
            self.started = now;
        }
    }

    pub fn target(&self) -> f64 {
        self.to
    }

    pub fn settles_at(&self) -> f64 {
        self.started + self.duration
    }

    pub fn moving(&self, now: f64) -> bool {
        now < self.settles_at()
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
