use super::params::{Choice, Number};
use super::units::Unit;
use super::{Band, Shape};

pub const MAX_BANDS: usize = 8;
pub const REQUIRED: [&str; 2] = ["shape", "frequency_hz"];
const SHAPES: [Shape; 3] = [Shape::Peak, Shape::LowShelf, Shape::HighShelf];

pub static BAND: [Number<Band>; 3] = [
    Number {
        name: "frequency_hz",
        label: "Frequency",
        unit: Unit::Hertz,
        range: (20.0, 20_000.0),
        default: 1000.0,
        speed: 10.0,
        read: |band| Some(band.frequency_hz),
        write: |band, value| band.frequency_hz = value,
    },
    Number {
        name: "gain_db",
        label: "Gain",
        unit: Unit::Decibels,
        range: (-24.0, 24.0),
        default: 0.0,
        speed: 0.1,
        read: |band| Some(band.gain_db),
        write: |band, value| band.gain_db = value,
    },
    Number {
        name: "q",
        label: "Q",
        unit: Unit::Quality,
        range: (0.1, 10.0),
        default: 0.7,
        speed: 0.05,
        read: |band| Some(band.q),
        write: |band, value| band.q = value,
    },
];

pub static BAND_SHAPE: Choice<Band> = Choice {
    name: "shape",
    label: "Shape",
    options: &["Peak", "Low", "High"],
    values: &["peak", "low_shelf", "high_shelf"],
    read: |band| SHAPES.iter().position(|s| *s == band.shape).unwrap_or(0),
    write: |band, option| band.shape = SHAPES[option],
};

impl Band {
    pub fn fresh() -> Self {
        let mut band = Self {
            shape: Shape::Peak,
            frequency_hz: 0.0,
            gain_db: 0.0,
            q: 0.0,
        };
        for number in &BAND {
            number.set(&mut band, number.default);
        }
        band
    }
}
