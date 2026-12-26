use super::dynamics::factor;
use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;

pub fn apply(pcm: &mut Pcm, gain_db: f64, control: &Control) -> Result<(), Failure> {
    let gain = factor(gain_db) as f32;
    for block in pcm.samples.chunks_mut(BLOCK) {
        control.check()?;
        for sample in block {
            *sample *= gain;
        }
    }
    Ok(())
}
