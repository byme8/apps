use crate::flow::params::{BAND, Number};
use crate::flow::units::Unit;
use crate::flow::{Band, Kind};

#[derive(Clone, Copy)]
pub enum Param {
    Own(&'static Number<Kind>),
    Band(usize, &'static Number<Band>),
}

impl Param {
    pub fn all(kind: &Kind) -> Vec<Self> {
        let own = kind.numbers().iter().map(Self::Own);
        let bands = (0..band_count(kind)).flat_map(|i| BAND.iter().map(move |n| Self::Band(i, n)));
        own.chain(bands).collect()
    }

    pub fn get(self, kind: &Kind) -> Option<f64> {
        match (self, kind) {
            (Self::Own(number), _) => number.get(kind),
            (Self::Band(i, number), Kind::Eq { bands }) => number.get(bands.get(i)?),
            _ => None,
        }
    }

    pub fn set(self, kind: &mut Kind, value: f64) {
        let shown = self.unit().format();
        if self.get(kind).is_some_and(|now| shown(now) == shown(value)) {
            return;
        }
        match (self, kind) {
            (Self::Own(number), kind) => kind.set(number, value),
            (Self::Band(i, number), Kind::Eq { bands }) => {
                if let Some(band) = bands.get_mut(i) {
                    number.set(band, value);
                }
            }
            _ => {}
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Own(number) => number.label.into(),
            Self::Band(i, number) => format!("Band {} {}", i + 1, number.label),
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Self::Own(number) => number.unit,
            Self::Band(_, number) => number.unit,
        }
    }

    pub fn range(self) -> (f64, f64) {
        match self {
            Self::Own(number) => number.range,
            Self::Band(_, number) => number.range,
        }
    }

    pub fn speed(self) -> f64 {
        match self {
            Self::Own(number) => number.speed,
            Self::Band(_, number) => number.speed,
        }
    }
}

pub fn band_count(kind: &Kind) -> usize {
    match kind {
        Kind::Eq { bands } => bands.len(),
        _ => 0,
    }
}
