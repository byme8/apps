use super::biquad::{Coefficients, run};
use super::render::{Control, Failure};
use super::{Band, Shape};
use crate::audio::Pcm;

pub fn apply(pcm: &mut Pcm, bands: &[Band], control: &Control) -> Result<(), Failure> {
    let rate = pcm.rate.max(1) as f64;
    for band in bands {
        let design = match band.shape {
            Shape::Peak => Coefficients::peak,
            Shape::LowShelf => Coefficients::low_shelf,
            Shape::HighShelf => Coefficients::high_shelf,
        };
        let coefficients = design(rate, band.frequency_hz, band.gain_db, band.q);
        run(pcm, &coefficients, control)?;
    }
    Ok(())
}
