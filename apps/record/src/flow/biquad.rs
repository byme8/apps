use std::f64::consts::{FRAC_1_SQRT_2, PI};

use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;

pub const HIGHEST_SHARE_OF_RATE: f64 = 0.45;
const SILENT_STATE: f64 = 1e-30;
const STEEP_SLOPE: u32 = 24;
const GENTLE_Q: [f64; 1] = [FRAC_1_SQRT_2];
const STEEP_Q: [f64; 2] = [0.541_196_10, 1.306_562_96];

pub struct Coefficients {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

struct Angle {
    cos: f64,
    alpha: f64,
}

impl Angle {
    fn new(rate: f64, frequency: f64, q: f64) -> Self {
        let w = 2.0 * PI * frequency.min(HIGHEST_SHARE_OF_RATE * rate) / rate;
        Self {
            cos: w.cos(),
            alpha: w.sin() / (2.0 * q),
        }
    }
}

impl Coefficients {
    fn normalised(b: [f64; 3], a: [f64; 3]) -> Self {
        Self {
            b0: b[0] / a[0],
            b1: b[1] / a[0],
            b2: b[2] / a[0],
            a1: a[1] / a[0],
            a2: a[2] / a[0],
        }
    }

    fn high_pass(rate: f64, frequency: f64, q: f64) -> Self {
        let Angle { cos, alpha } = Angle::new(rate, frequency, q);
        let edge = (1.0 + cos) / 2.0;
        Self::normalised(
            [edge, -2.0 * edge, edge],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub fn band_pass(rate: f64, frequency: f64, q: f64) -> Self {
        let Angle { cos, alpha } = Angle::new(rate, frequency, q);
        Self::normalised([alpha, 0.0, -alpha], [1.0 + alpha, -2.0 * cos, 1.0 - alpha])
    }

    pub fn peak(rate: f64, frequency: f64, gain_db: f64, q: f64) -> Self {
        let Angle { cos, alpha } = Angle::new(rate, frequency, q);
        let a = 10f64.powf(gain_db / 40.0);
        Self::normalised(
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        )
    }

    pub fn low_shelf(rate: f64, frequency: f64, gain_db: f64, q: f64) -> Self {
        Self::shelf(rate, frequency, gain_db, q, 1.0)
    }

    pub fn high_shelf(rate: f64, frequency: f64, gain_db: f64, q: f64) -> Self {
        Self::shelf(rate, frequency, gain_db, q, -1.0)
    }

    fn shelf(rate: f64, frequency: f64, gain_db: f64, q: f64, side: f64) -> Self {
        let Angle { cos, alpha } = Angle::new(rate, frequency, q);
        let c = side * cos;
        let a = 10f64.powf(gain_db / 40.0);
        let s = 2.0 * a.sqrt() * alpha;
        let (sum, difference) = (a + 1.0, a - 1.0);
        Self::normalised(
            [
                a * (sum - difference * c + s),
                side * 2.0 * a * (difference - sum * c),
                a * (sum - difference * c - s),
            ],
            [
                sum + difference * c + s,
                side * -2.0 * (difference + sum * c),
                sum + difference * c - s,
            ],
        )
    }
}

#[derive(Clone, Copy, Default)]
pub struct State {
    z1: f64,
    z2: f64,
}

impl State {
    pub fn step(&mut self, c: &Coefficients, x: f64) -> f64 {
        let y = c.b0 * x + self.z1;
        self.z1 = c.b1 * x - c.a1 * y + self.z2;
        self.z2 = c.b2 * x - c.a2 * y;
        y
    }

    pub fn settle(&mut self) {
        for z in [&mut self.z1, &mut self.z2] {
            if z.abs() < SILENT_STATE {
                *z = 0.0;
            }
        }
    }
}

pub fn run(pcm: &mut Pcm, coefficients: &Coefficients, control: &Control) -> Result<(), Failure> {
    let channels = pcm.channels.max(1) as usize;
    let mut states = vec![State::default(); channels];
    for block in pcm.samples.chunks_mut(BLOCK * channels) {
        control.check()?;
        for frame in block.chunks_mut(channels) {
            for (sample, state) in frame.iter_mut().zip(&mut states) {
                *sample = state.step(coefficients, *sample as f64) as f32;
            }
        }
        states.iter_mut().for_each(State::settle);
    }
    Ok(())
}

pub fn high_pass(
    pcm: &mut Pcm,
    frequency: f64,
    slope: u32,
    control: &Control,
) -> Result<(), Failure> {
    let rate = pcm.rate.max(1) as f64;
    let qualities: &[f64] = if slope >= STEEP_SLOPE {
        &STEEP_Q
    } else {
        &GENTLE_Q
    };
    for &q in qualities {
        run(pcm, &Coefficients::high_pass(rate, frequency, q), control)?;
    }
    Ok(())
}
