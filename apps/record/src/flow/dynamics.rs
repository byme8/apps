use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;

const FLOOR: f64 = 1e-6;
const SETTLED_DB: f64 = 1e-9;

pub fn decibels(level: f64) -> f64 {
    20.0 * level.max(FLOOR).log10()
}

pub fn factor(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

pub struct Smoother {
    keep_attack: f64,
    keep_release: f64,
    held: f64,
    level: f64,
}

impl Smoother {
    pub fn new(attack_ms: f64, release_ms: f64, rate: f64) -> Self {
        let keep = |ms: f64| (-1.0 / (ms / 1000.0 * rate)).exp();
        Self {
            keep_attack: keep(attack_ms),
            keep_release: keep(release_ms),
            held: 0.0,
            level: 0.0,
        }
    }

    pub fn step(&mut self, reduction: f64) -> f64 {
        let released = self.keep_release * self.held + (1.0 - self.keep_release) * reduction;
        self.held = reduction.max(released);
        self.level = self.keep_attack * self.level + (1.0 - self.keep_attack) * self.held;
        if self.level < SETTLED_DB && self.held < SETTLED_DB {
            (self.held, self.level) = (0.0, 0.0);
        }
        self.level
    }
}

pub struct Compressor {
    pub threshold_db: f64,
    pub ratio: f64,
    pub knee_db: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    pub makeup_db: f64,
}

impl Compressor {
    fn reduction(&self, level: f64) -> f64 {
        let over = level - self.threshold_db;
        let slope = 1.0 - 1.0 / self.ratio;
        if 2.0 * over < -self.knee_db {
            0.0
        } else if self.knee_db > 0.0 && 2.0 * over <= self.knee_db {
            slope * (over + self.knee_db / 2.0).powi(2) / (2.0 * self.knee_db)
        } else {
            slope * over
        }
    }

    pub fn apply(&self, pcm: &mut Pcm, control: &Control) -> Result<(), Failure> {
        let channels = pcm.channels.max(1) as usize;
        let mut smoother = Smoother::new(self.attack_ms, self.release_ms, pcm.rate.max(1) as f64);
        for block in pcm.samples.chunks_mut(BLOCK * channels) {
            control.check()?;
            for frame in block.chunks_mut(channels) {
                let peak = frame.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
                let reduction = smoother.step(self.reduction(decibels(peak as f64)));
                let gain = factor(self.makeup_db - reduction) as f32;
                for sample in frame {
                    *sample *= gain;
                }
            }
        }
        Ok(())
    }
}
